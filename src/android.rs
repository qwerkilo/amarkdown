//! Android-only SAF transport: calls the thin Kotlin shell (`dev.amarkdown.SafBridge`) over JNI.
//!
//! The Rust core stays platform-agnostic; this module is compiled only for Android and implements
//! [`SafTransport`] with Rune's recorded `JavaVM` and the JNI 1.6 function tables from
//! `rune_core::android_ffi`. All calls happen on the UI thread inside Rune's Android host, where
//! `FindClass` resolves app classes with the app's own class loader.

use std::ffi::{CStr, c_void};
use std::ptr;

use rune_core::android_ffi::{
    JNI_FALSE, JNIEnv, JNIInvokeInterface_, JavaVM, JavaVMAttachArgs, jbyte, jbyteArray, jclass,
    jmethodID, jobject, jstring, jvalue,
};
use rune_core::android_jni::{JniAttachArgs, JniInvokeOps, notify_vm, with_attached_env};

use crate::external::{
    ExternalDocuments, ExternalOpenState, parse_open_status, parse_write_result,
};
use crate::files::FileError;
use crate::image_picker::{ImagePickError, ImagePicker, PickOutcome, PickedImage};
use crate::saf::{SafProvider, SafTransport};
use crate::settings::{SettingsError, SettingsStore, settings_result_from_wire};
use crate::share::{ShareError, Sharer, share_result_from_wire};
use crate::theme_file::{
    ThemeFileIo, ThemeFileIoError, ThemeFileOpenOutcome, ThemeFileSaveOutcome, ThemeOpenStatus,
    ThemeSaveStatus, parse_theme_file_launch, parse_theme_open_status, parse_theme_save_status,
};
use crate::wire::{image as image_wire, saf as saf_wire};

const BRIDGE_CLASS: &CStr = c"dev/amarkdown/SafBridge";
const IMAGE_BRIDGE_CLASS: &CStr = c"dev/amarkdown/ImageBridge";
const SETTINGS_BRIDGE_CLASS: &CStr = c"dev/amarkdown/SettingsBridge";
const SHARE_BRIDGE_CLASS: &CStr = c"dev/amarkdown/ShareBridge";
const EXTERNAL_BRIDGE_CLASS: &CStr = c"dev/amarkdown/ExternalFileBridge";
const SIG_STRING: &CStr = c"()Ljava/lang/String;";
const SIG_BYTES: &CStr = c"()[B";
const SIG_LIST: &CStr = c"(Ljava/lang/String;)[B";
const SIG_WRITE: &CStr = c"(Ljava/lang/String;[B)Ljava/lang/String;";
const SIG_BYTES_TO_STRING: &CStr = c"([B)Ljava/lang/String;";
const SIG_ONE_STRING: &CStr = c"(Ljava/lang/String;)Ljava/lang/String;";
const SIG_TWO_STRINGS: &CStr = c"(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;";

#[derive(Clone, Copy)]
struct AndroidJniOps;

unsafe fn vm_table<'a>(vm: *mut JavaVM) -> Option<&'a JNIInvokeInterface_> {
    if vm.is_null() {
        return None;
    }
    // SAFETY: caller guarantees `vm` is a valid `JavaVM*` for the call.
    unsafe { (*vm).as_ref() }
}

// SAFETY: delegates directly to the VM's typed JNI 1.6 invoke table, matching Rune's own Android
// bridge implementation.
unsafe impl JniInvokeOps for AndroidJniOps {
    unsafe fn get_env(vm: *mut c_void, penv: *mut *mut c_void, version: i32) -> Option<i32> {
        let vm = vm.cast::<JavaVM>();
        // SAFETY: `vm` is valid and `penv` is a writable out-pointer.
        unsafe {
            let get_env = vm_table(vm)?.GetEnv?;
            Some(get_env(vm, penv, version))
        }
    }

    unsafe fn attach_daemon(
        vm: *mut c_void,
        penv: *mut *mut c_void,
        args: &JniAttachArgs,
    ) -> Option<i32> {
        let vm = vm.cast::<JavaVM>();
        let mut raw_args = JavaVMAttachArgs {
            version: args.version,
            name: args.name,
            group: args.group.cast(),
        };
        // SAFETY: `vm` is valid; `raw_args` lives across the call and its name is null or a valid
        // NUL-terminated Modified UTF-8 string.
        unsafe {
            let attach = vm_table(vm)?.AttachCurrentThreadAsDaemon?;
            Some(attach(
                vm,
                penv,
                ptr::from_mut(&mut raw_args).cast::<c_void>(),
            ))
        }
    }

    unsafe fn attach(vm: *mut c_void, penv: *mut *mut c_void, args: &JniAttachArgs) -> Option<i32> {
        let vm = vm.cast::<JavaVM>();
        let mut raw_args = JavaVMAttachArgs {
            version: args.version,
            name: args.name,
            group: args.group.cast(),
        };
        // SAFETY: `vm` is valid; `raw_args` lives across the call and its name is null or a valid
        // NUL-terminated Modified UTF-8 string.
        unsafe {
            let attach = vm_table(vm)?.AttachCurrentThread?;
            Some(attach(
                vm,
                penv,
                ptr::from_mut(&mut raw_args).cast::<c_void>(),
            ))
        }
    }

    unsafe fn detach(vm: *mut c_void) {
        let vm = vm.cast::<JavaVM>();
        // SAFETY: `vm` is the live `JavaVM*` and this thread is attached.
        unsafe {
            if let Some(detach) = vm_table(vm).and_then(|table| table.DetachCurrentThread) {
                let _ = detach(vm);
            }
        }
    }
}

/// Runs `f` with the process `JNIEnv*` attached to this thread.
fn with_env<R>(f: impl FnOnce(*mut JNIEnv) -> R) -> Option<R> {
    let vm = notify_vm().cast::<JavaVM>();
    if vm.is_null() {
        return None;
    }
    // SAFETY: `vm` is the process-lifetime JavaVM recorded by Rune's JNI_OnLoad.
    unsafe {
        with_attached_env::<AndroidJniOps, _>(vm.cast::<c_void>(), |env| f(env.cast::<JNIEnv>()))
    }
}

/// Clears a pending Java exception, returning whether one was thrown.
unsafe fn clear_exception(env: *mut JNIEnv) -> bool {
    // SAFETY: `env` is a valid `JNIEnv*` on this thread.
    unsafe {
        let Some(check) = (**env).ExceptionCheck else {
            return false;
        };
        if check(env) == JNI_FALSE {
            return false;
        }
        if let Some(clear) = (**env).ExceptionClear {
            clear(env);
        }
        true
    }
}

unsafe fn delete_local(env: *mut JNIEnv, obj: jobject) {
    if obj.is_null() {
        return;
    }
    // SAFETY: `env` is valid and `obj` is a live local reference.
    unsafe {
        if let Some(delete) = (**env).DeleteLocalRef {
            delete(env, obj);
        }
    }
}

unsafe fn find_class(env: *mut JNIEnv, class_name: &CStr) -> Option<jclass> {
    // SAFETY: `env` is valid and the class name is NUL-terminated.
    unsafe {
        let find = (**env).FindClass?;
        let class = find(env, class_name.as_ptr());
        if clear_exception(env) || class.is_null() {
            delete_local(env, class);
            return None;
        }
        Some(class)
    }
}

unsafe fn find_bridge(env: *mut JNIEnv) -> Option<jclass> {
    // SAFETY: `env` is valid on this thread.
    unsafe { find_class(env, BRIDGE_CLASS) }
}

unsafe fn static_method(
    env: *mut JNIEnv,
    class: jclass,
    name: &CStr,
    sig: &CStr,
) -> Option<jmethodID> {
    // SAFETY: `env`, `class`, `name` and `sig` are valid.
    unsafe {
        let get = (**env).GetStaticMethodID?;
        let id = get(env, class, name.as_ptr(), sig.as_ptr());
        if clear_exception(env) || id.is_null() {
            return None;
        }
        Some(id)
    }
}

unsafe fn call_static_object(
    env: *mut JNIEnv,
    class: jclass,
    name: &CStr,
    sig: &CStr,
    args: &[jvalue],
) -> Option<jobject> {
    // SAFETY: `env`, `class` and the jvalue arguments are valid for the duration of the call.
    unsafe {
        let id = static_method(env, class, name, sig)?;
        let call = (**env).CallStaticObjectMethodA?;
        let args = if args.is_empty() {
            ptr::null()
        } else {
            args.as_ptr()
        };
        let result = call(env, class, id, args);
        if clear_exception(env) {
            delete_local(env, result);
            return None;
        }
        if result.is_null() {
            return None;
        }
        Some(result)
    }
}

/// Creates a Java `String` from UTF-16, avoiding Modified UTF-8 issues for arbitrary names.
unsafe fn new_jstring(env: *mut JNIEnv, text: &str) -> Option<jstring> {
    let utf16: Vec<u16> = text.encode_utf16().collect();
    // SAFETY: `env` is valid and `utf16` lives across the call.
    unsafe {
        let new = (**env).NewString?;
        let string = new(env, utf16.as_ptr(), utf16.len() as i32);
        if clear_exception(env) || string.is_null() {
            delete_local(env, string);
            return None;
        }
        Some(string)
    }
}

unsafe fn read_jstring(env: *mut JNIEnv, string: jstring) -> Option<String> {
    if string.is_null() {
        return None;
    }
    // SAFETY: `env` is valid, `string` is a live Java string reference, and the returned UTF-16
    // buffer is copied before ReleaseStringChars is called.
    unsafe {
        let get_len = (**env).GetStringLength?;
        let get_chars = (**env).GetStringChars?;
        let release = (**env).ReleaseStringChars?;
        let len = get_len(env, string);
        if clear_exception(env) || len < 0 {
            return None;
        }
        let mut is_copy: u8 = 0;
        let chars = get_chars(env, string, &mut is_copy);
        if clear_exception(env) || chars.is_null() {
            if !chars.is_null() {
                release(env, string, chars);
            }
            return None;
        }
        let text = String::from_utf16(std::slice::from_raw_parts(chars, len as usize)).ok();
        release(env, string, chars);
        if clear_exception(env) {
            return None;
        }
        text
    }
}

unsafe fn new_jbyte_array(env: *mut JNIEnv, bytes: &[u8]) -> Option<jbyteArray> {
    let len = i32::try_from(bytes.len()).ok()?;
    // SAFETY: `env` is valid; the array is allocated before its region is filled.
    unsafe {
        let new = (**env).NewByteArray?;
        let array = new(env, len);
        if clear_exception(env) || array.is_null() {
            delete_local(env, array);
            return None;
        }
        if len > 0 {
            let set = (**env).SetByteArrayRegion?;
            set(env, array, 0, len, bytes.as_ptr().cast::<jbyte>());
            if clear_exception(env) {
                delete_local(env, array);
                return None;
            }
        }
        Some(array)
    }
}

unsafe fn read_jbyte_array(env: *mut JNIEnv, array: jbyteArray) -> Option<Vec<u8>> {
    if array.is_null() {
        return None;
    }
    // SAFETY: `env` is valid, `array` is a live byte array, and `raw` holds `len` bytes.
    unsafe {
        let get_len = (**env).GetArrayLength?;
        let get_region = (**env).GetByteArrayRegion?;
        let len = get_len(env, array);
        if clear_exception(env) || len < 0 {
            return None;
        }
        if len == 0 {
            return Some(Vec::new());
        }
        let mut raw: Vec<jbyte> = vec![0; len as usize];
        get_region(env, array, 0, len, raw.as_mut_ptr());
        if clear_exception(env) {
            return None;
        }
        Some(raw.into_iter().map(|byte| byte as u8).collect())
    }
}

fn call_string_on(class_name: &CStr, name: &CStr, sig: &CStr) -> Option<String> {
    with_env(|env| {
        // SAFETY: `env` is attached on this thread; every local ref is deleted before returning.
        unsafe {
            let class = find_class(env, class_name)?;
            let result = call_static_object(env, class, name, sig, &[]).and_then(|string| {
                let text = read_jstring(env, string);
                delete_local(env, string);
                text
            });
            delete_local(env, class);
            result
        }
    })
    .flatten()
}

fn call_string(name: &CStr, sig: &CStr) -> Option<String> {
    call_string_on(BRIDGE_CLASS, name, sig)
}

/// Calls a static `SafBridge` method taking string arguments and returning a Java `String`.
fn call_string_method(name: &CStr, sig: &CStr, args: &[&str]) -> Option<String> {
    call_string_method_on(BRIDGE_CLASS, name, sig, args)
}

/// Calls a static method on `class_name` taking string arguments and returning a Java `String`.
fn call_string_method_on(
    class_name: &CStr,
    name: &CStr,
    sig: &CStr,
    args: &[&str],
) -> Option<String> {
    with_env(|env| {
        // SAFETY: `env` is attached on this thread; every local ref is deleted before returning.
        unsafe {
            let class = find_class(env, class_name)?;
            let result = call_static_with_strings(env, class, name, sig, args);
            delete_local(env, class);
            result
        }
    })
    .flatten()
}

/// Calls `name` on `class` with `args`, copying the returned Java string before releasing local
/// references.
unsafe fn call_static_with_strings(
    env: *mut JNIEnv,
    class: jclass,
    name: &CStr,
    sig: &CStr,
    args: &[&str],
) -> Option<String> {
    // SAFETY: `env` and `class` are valid; every created local ref is deleted before returning.
    unsafe {
        let mut jargs: Vec<jstring> = Vec::with_capacity(args.len());
        for arg in args {
            match new_jstring(env, arg) {
                Some(jarg) => jargs.push(jarg),
                None => {
                    for jarg in jargs {
                        delete_local(env, jarg);
                    }
                    return None;
                }
            }
        }
        let values: Vec<jvalue> = jargs.iter().map(|jarg| jvalue { l: *jarg }).collect();
        let object = call_static_object(env, class, name, sig, &values);
        for jarg in jargs {
            delete_local(env, jarg);
        }
        let string = object?;
        let text = read_jstring(env, string);
        delete_local(env, string);
        text
    }
}

/// Calls a no-argument static method returning a Java `byte[]`, copying the bytes before
/// releasing the local references.
fn call_no_arg_bytes(class_name: &CStr, name: &CStr) -> Option<Vec<u8>> {
    with_env(|env| {
        // SAFETY: `env` is attached on this thread; every local ref is deleted before returning.
        unsafe {
            let class = find_class(env, class_name)?;
            let result = (|| {
                let array = call_static_object(env, class, name, SIG_BYTES, &[])?;
                let bytes = read_jbyte_array(env, array);
                delete_local(env, array);
                bytes
            })();
            delete_local(env, class);
            result
        }
    })
    .flatten()
}

unsafe fn call_with_string(
    env: *mut JNIEnv,
    class: jclass,
    name: &CStr,
    sig: &CStr,
    arg: &str,
) -> Option<jobject> {
    // SAFETY: `env` and `class` are valid; local refs are deleted before returning.
    unsafe {
        let jarg = new_jstring(env, arg)?;
        let args = [jvalue { l: jarg }];
        let result = call_static_object(env, class, name, sig, &args);
        delete_local(env, jarg);
        result
    }
}

/// Calls a static `SafBridge` method taking `(String, byte[])` and returning a Java `String`.
/// Cleans up the path local reference if allocating the byte-array local reference fails.
unsafe fn call_with_string_and_bytes(
    env: *mut JNIEnv,
    class: jclass,
    name: &CStr,
    sig: &CStr,
    path: &str,
    bytes: &[u8],
) -> Option<String> {
    // SAFETY: `env` and `class` are valid; every created local ref is deleted before returning.
    unsafe {
        let jpath = new_jstring(env, path)?;
        let jbytes = match new_jbyte_array(env, bytes) {
            Some(jbytes) => jbytes,
            None => {
                delete_local(env, jpath);
                return None;
            }
        };
        let args = [jvalue { l: jpath }, jvalue { l: jbytes }];
        let result = call_static_object(env, class, name, sig, &args);
        delete_local(env, jpath);
        delete_local(env, jbytes);
        let string = result?;
        let text = read_jstring(env, string);
        delete_local(env, string);
        text
    }
}

fn call_string_with_bytes(name: &CStr, sig: &CStr, path: &str, bytes: &[u8]) -> Option<String> {
    with_env(|env| {
        // SAFETY: `env` is attached on this thread; every local ref is deleted before returning.
        unsafe {
            let class = find_bridge(env)?;
            let result = call_with_string_and_bytes(env, class, name, sig, path, bytes);
            delete_local(env, class);
            result
        }
    })
    .flatten()
}

/// Calls a static method on `class` taking one `byte[]` and returning a Java `String`.
unsafe fn call_with_bytes(
    env: *mut JNIEnv,
    class: jclass,
    name: &CStr,
    sig: &CStr,
    bytes: &[u8],
) -> Option<String> {
    // SAFETY: `env` and `class` are valid; every created local ref is deleted before returning.
    unsafe {
        let jbytes = new_jbyte_array(env, bytes)?;
        let args = [jvalue { l: jbytes }];
        let result = call_static_object(env, class, name, sig, &args);
        delete_local(env, jbytes);
        let string = result?;
        let text = read_jstring(env, string);
        delete_local(env, string);
        text
    }
}

/// Calls a static method on `class_name` taking one `byte[]` and returning a Java `String`.
fn call_bytes_to_string(
    class_name: &CStr,
    name: &CStr,
    sig: &CStr,
    bytes: &[u8],
) -> Option<String> {
    with_env(|env| {
        // SAFETY: `env` is attached on this thread; every local ref is deleted before returning.
        unsafe {
            let class = find_class(env, class_name)?;
            let result = call_with_bytes(env, class, name, sig, bytes);
            delete_local(env, class);
            result
        }
    })
    .flatten()
}

fn call_external_string(name: &CStr) -> Option<String> {
    call_string_on(EXTERNAL_BRIDGE_CLASS, name, SIG_STRING)
}

/// SAF transport backed by JNI calls into Kotlin's `dev.amarkdown.SafBridge`.
struct JniSafTransport;

impl SafTransport for JniSafTransport {
    fn root_status(&self) -> String {
        call_string(c"rootStatus", SIG_STRING)
            .unwrap_or_else(|| saf_wire::STATUS_REVOKED.to_owned())
    }

    fn pick_folder(&self) -> String {
        call_string(c"pickFolder", SIG_STRING)
            .unwrap_or_else(|| saf_wire::PICK_UNAVAILABLE.to_owned())
    }

    fn take_pick_error(&self) -> Option<String> {
        let code = call_string(c"takePickError", SIG_STRING)?;
        (code.trim() != saf_wire::PICK_ERROR_NONE).then_some(code)
    }

    fn list_dir(&self, path: &str) -> String {
        with_env(|env| {
            // SAFETY: `env` is attached on this thread; every local ref is deleted before returning.
            unsafe {
                let class = find_bridge(env)?;
                let result = (|| {
                    let array = call_with_string(env, class, c"listDir", SIG_LIST, path)?;
                    let bytes = read_jbyte_array(env, array);
                    delete_local(env, array);
                    let bytes = bytes?;
                    String::from_utf8(bytes).ok()
                })();
                delete_local(env, class);
                result
            }
        })
        .flatten()
        .unwrap_or_else(|| saf_wire::JSON_UNREADABLE.to_owned())
    }

    fn read_file(&self, path: &str) -> Option<Vec<u8>> {
        with_env(|env| {
            // SAFETY: `env` is attached on this thread; every local ref is deleted before returning.
            unsafe {
                let class = find_bridge(env)?;
                let result = (|| {
                    let array = call_with_string(env, class, c"readFile", SIG_LIST, path)?;
                    let bytes = read_jbyte_array(env, array);
                    delete_local(env, array);
                    bytes
                })();
                delete_local(env, class);
                result
            }
        })
        .flatten()
    }

    fn last_error(&self) -> String {
        call_string(c"lastError", SIG_STRING)
            .unwrap_or_else(|| saf_wire::ERROR_UNREADABLE.to_owned())
    }

    fn write_file(&self, path: &str, bytes: &[u8]) -> String {
        call_string_with_bytes(c"writeFile", SIG_WRITE, path, bytes)
            .unwrap_or_else(|| saf_wire::ERROR_UNREADABLE.to_owned())
    }

    fn create_file(&self, path: &str, bytes: &[u8]) -> String {
        call_string_with_bytes(c"createFile", SIG_WRITE, path, bytes)
            .unwrap_or_else(|| saf_wire::ERROR_UNWRITABLE.to_owned())
    }

    fn create_dir(&self, path: &str) -> String {
        call_string_method(c"createDir", SIG_ONE_STRING, &[path])
            .unwrap_or_else(|| saf_wire::ERROR_UNWRITABLE.to_owned())
    }

    fn rename(&self, from: &str, to: &str) -> String {
        call_string_method(c"rename", SIG_TWO_STRINGS, &[from, to])
            .unwrap_or_else(|| saf_wire::ERROR_UNWRITABLE.to_owned())
    }

    fn delete(&self, path: &str) -> String {
        call_string_method(c"delete", SIG_ONE_STRING, &[path])
            .unwrap_or_else(|| saf_wire::ERROR_UNWRITABLE.to_owned())
    }

    fn roots_json(&self) -> String {
        call_string(c"rootsJson", SIG_STRING)
            .unwrap_or_else(|| saf_wire::JSON_UNREADABLE.to_owned())
    }

    fn roots_revision(&self) -> String {
        call_string(c"rootsRevision", SIG_STRING).unwrap_or_else(|| "0".to_owned())
    }

    fn select_root(&self, id: &str) -> String {
        call_string_method(c"selectRoot", SIG_ONE_STRING, &[id])
            .unwrap_or_else(|| saf_wire::ERROR_UNREADABLE.to_owned())
    }

    fn remove_root(&self, id: &str) -> String {
        call_string_method(c"removeRoot", SIG_ONE_STRING, &[id])
            .unwrap_or_else(|| saf_wire::ERROR_UNREADABLE.to_owned())
    }
}

/// The Android notes-root backend: SAF folder status and file operations through Kotlin's bridge.
pub fn saf_provider() -> SafProvider {
    SafProvider::new(JniSafTransport)
}

/// Android [`ImagePicker`]: launches the Kotlin `ImageBridge` system picker and polls its
/// one-shot JNI result on the UI thread from the app's poll hook.
pub struct AndroidImagePicker;

impl ImagePicker for AndroidImagePicker {
    fn pick(&mut self) -> PickOutcome {
        match call_string_on(IMAGE_BRIDGE_CLASS, c"pickImage", SIG_STRING).as_deref() {
            Some(image_wire::PICK_OK) => PickOutcome::Pending,
            _ => PickOutcome::Failed(ImagePickError::PickerUnavailable),
        }
    }

    fn take_result(&mut self) -> Option<PickOutcome> {
        let status = call_string_on(IMAGE_BRIDGE_CLASS, c"takeResultStatus", SIG_STRING)?;
        match status.as_str() {
            image_wire::STATUS_NONE | image_wire::STATUS_PENDING => None,
            image_wire::STATUS_CANCELLED => Some(PickOutcome::Cancelled),
            image_wire::STATUS_ERROR => {
                Some(PickOutcome::Failed(ImagePickError::PickerUnavailable))
            }
            image_wire::STATUS_READ_ERROR => Some(PickOutcome::Failed(ImagePickError::ReadFailed)),
            image_wire::STATUS_TOO_LARGE => Some(PickOutcome::Failed(ImagePickError::TooLarge)),
            image_wire::STATUS_PICKED => {
                let name = call_string_on(IMAGE_BRIDGE_CLASS, c"takeResultName", SIG_STRING);
                match call_no_arg_bytes(IMAGE_BRIDGE_CLASS, c"takeResultBytes") {
                    Some(bytes) if !bytes.is_empty() => {
                        Some(PickOutcome::Picked(PickedImage { bytes, name }))
                    }
                    _ => Some(PickOutcome::Failed(ImagePickError::ReadFailed)),
                }
            }
            _ => Some(PickOutcome::Failed(ImagePickError::PickerUnavailable)),
        }
    }
}

/// The Android image picker seam used by `State::default`.
pub fn image_picker() -> AndroidImagePicker {
    AndroidImagePicker
}

/// Android [`ThemeFileIo`]: launches Kotlin `SafBridge` SAF document pickers and polls their
/// one-shot JNI status/bytes on the UI thread from the app poll hook.
pub struct AndroidThemeFileIo;

impl ThemeFileIo for AndroidThemeFileIo {
    fn open(&mut self) -> ThemeFileOpenOutcome {
        let Some(code) = call_string(c"openThemeFile", SIG_STRING) else {
            return ThemeFileOpenOutcome::Failed(ThemeFileIoError::Failed);
        };
        match parse_theme_file_launch(&code) {
            Ok(()) => ThemeFileOpenOutcome::Pending,
            Err(error) => ThemeFileOpenOutcome::Failed(error),
        }
    }

    fn save(&mut self, suggested_name: &str, bytes: &[u8]) -> ThemeFileSaveOutcome {
        let Some(code) = call_string_with_bytes(c"saveThemeFile", SIG_WRITE, suggested_name, bytes)
        else {
            return ThemeFileSaveOutcome::Failed(ThemeFileIoError::Failed);
        };
        match parse_theme_file_launch(&code) {
            Ok(()) => ThemeFileSaveOutcome::Pending,
            Err(error) => ThemeFileSaveOutcome::Failed(error),
        }
    }

    fn take_open_result(&mut self) -> Option<ThemeFileOpenOutcome> {
        let Some(status) = call_string(c"takeThemeOpenStatus", SIG_STRING) else {
            return Some(ThemeFileOpenOutcome::Failed(ThemeFileIoError::Failed));
        };
        match parse_theme_open_status(&status) {
            ThemeOpenStatus::None | ThemeOpenStatus::Pending => None,
            ThemeOpenStatus::Picked => Some(
                match call_no_arg_bytes(BRIDGE_CLASS, c"takeThemeOpenBytes") {
                    Some(bytes) => ThemeFileOpenOutcome::Opened(bytes),
                    None => ThemeFileOpenOutcome::Failed(ThemeFileIoError::ReadFailed),
                },
            ),
            ThemeOpenStatus::Cancelled => Some(ThemeFileOpenOutcome::Cancelled),
            ThemeOpenStatus::ReadFailed => {
                Some(ThemeFileOpenOutcome::Failed(ThemeFileIoError::ReadFailed))
            }
            ThemeOpenStatus::TooLarge => {
                Some(ThemeFileOpenOutcome::Failed(ThemeFileIoError::TooLarge))
            }
            ThemeOpenStatus::Failed => Some(ThemeFileOpenOutcome::Failed(ThemeFileIoError::Failed)),
        }
    }

    fn take_save_result(&mut self) -> Option<ThemeFileSaveOutcome> {
        let Some(status) = call_string(c"takeThemeSaveStatus", SIG_STRING) else {
            return Some(ThemeFileSaveOutcome::Failed(ThemeFileIoError::Failed));
        };
        match parse_theme_save_status(&status) {
            ThemeSaveStatus::None | ThemeSaveStatus::Pending => None,
            ThemeSaveStatus::Saved => Some(ThemeFileSaveOutcome::Saved),
            ThemeSaveStatus::Cancelled => Some(ThemeFileSaveOutcome::Cancelled),
            ThemeSaveStatus::WriteFailed => {
                Some(ThemeFileSaveOutcome::Failed(ThemeFileIoError::WriteFailed))
            }
            ThemeSaveStatus::Failed => Some(ThemeFileSaveOutcome::Failed(ThemeFileIoError::Failed)),
        }
    }
}

/// The Android theme-file seam used by `State::default`.
pub fn theme_file_io() -> AndroidThemeFileIo {
    AndroidThemeFileIo
}

/// Android [`SettingsStore`]: reads/writes SharedPreferences through Kotlin's `SettingsBridge`.
pub struct AndroidSettings;

impl SettingsStore for AndroidSettings {
    fn get(&self, key: &str) -> Option<String> {
        call_string_method_on(SETTINGS_BRIDGE_CLASS, c"getSetting", SIG_ONE_STRING, &[key])
    }

    fn set(&self, key: &str, value: &str) -> Result<(), SettingsError> {
        match call_string_method_on(
            SETTINGS_BRIDGE_CLASS,
            c"setSetting",
            SIG_TWO_STRINGS,
            &[key, value],
        ) {
            Some(code) => settings_result_from_wire(&code),
            None => Err(SettingsError::Unavailable),
        }
    }
}

/// The Android settings store used by `State::default`.
pub fn settings_store() -> AndroidSettings {
    AndroidSettings
}

/// Android [`Sharer`]: opens the system chooser through Kotlin's `ShareBridge`.
pub struct AndroidSharer;

impl Sharer for AndroidSharer {
    fn share(&self, subject: &str, markdown: &str) -> Result<(), ShareError> {
        match call_string_method_on(
            SHARE_BRIDGE_CLASS,
            c"shareText",
            SIG_TWO_STRINGS,
            &[subject, markdown],
        ) {
            Some(code) => share_result_from_wire(&code),
            None => Err(ShareError::Unavailable),
        }
    }
}

/// The Android share seam used by `State::default`.
pub fn sharer() -> AndroidSharer {
    AndroidSharer
}

/// Android [`ExternalDocuments`]: polls Kotlin's `ExternalFileBridge` one-shot pending open result
/// and reads/writes the active external URI on the UI thread through JNI.
pub struct AndroidExternalDocuments;

impl ExternalDocuments for AndroidExternalDocuments {
    fn open_state(&self) -> ExternalOpenState {
        let Some(code) = call_external_string(c"takePendingOpenStatus") else {
            return ExternalOpenState::None;
        };
        parse_open_status(&code)
    }

    fn pending_name(&self) -> Option<String> {
        call_external_string(c"takePendingOpenName")
    }

    fn take_pending_bytes(&self) -> Option<Vec<u8>> {
        call_no_arg_bytes(EXTERNAL_BRIDGE_CLASS, c"takePendingOpenBytes")
    }

    fn accept_pending(&self) -> bool {
        call_external_string(c"acceptPendingOpen").as_deref() == Some(saf_wire::RESULT_OK)
    }

    fn discard_pending(&self) {
        let _ = call_external_string(c"discardPendingOpen");
    }

    fn write_active(&self, bytes: &[u8]) -> Result<(), FileError> {
        let code = call_bytes_to_string(
            EXTERNAL_BRIDGE_CLASS,
            c"writeActive",
            SIG_BYTES_TO_STRING,
            bytes,
        )
        .unwrap_or_else(|| saf_wire::ERROR_UNWRITABLE.to_owned());
        parse_write_result(&code)
    }

    fn clear_active(&self) {
        let _ = call_external_string(c"clearActive");
    }
}

/// The Android external-file seam used by `State::default`.
pub fn external_documents() -> AndroidExternalDocuments {
    AndroidExternalDocuments
}
