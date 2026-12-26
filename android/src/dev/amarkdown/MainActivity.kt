package dev.amarkdown

import android.content.Intent
import android.os.Bundle
import dev.rune.RuneActivity

/**
 * Thin shell around Rune's [RuneActivity] that owns the SAF folder picker result.
 *
 * Rust starts the app through `rune::android_main!`; all document access goes through
 * [SafBridge], which this activity binds before `super.onCreate` so the persisted tree is
 * available when Rune builds its initial state.
 */
class MainActivity : RuneActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        SafBridge.bind(this)
        ImageBridge.bind(this)
        SettingsBridge.bind(this)
        ShareBridge.bind(this)
        super.onCreate(savedInstanceState)
    }

    override fun onResume() {
        // Force the next lifecycle folder sync to re-probe SAF reachability (no timer polling).
        SafBridge.onAppForeground()
        super.onResume()
    }

    override fun onDestroy() {
        ShareBridge.unbind(this)
        SettingsBridge.unbind(this)
        ImageBridge.unbind(this)
        SafBridge.unbind(this)
        super.onDestroy()
    }

    @Suppress("DEPRECATION")
    @Deprecated("Deprecated in Android 11; RuneActivity avoids AndroidX.")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        if (requestCode == SafBridge.REQUEST_PICK_TREE) {
            SafBridge.onTreePicked(this, resultCode, data)
            return
        }
        if (requestCode == ImageBridge.REQUEST_PICK_IMAGE) {
            ImageBridge.onImagePicked(this, resultCode, data)
            return
        }
        if (requestCode == SafBridge.REQUEST_THEME_OPEN) {
            SafBridge.onThemeFileOpened(this, resultCode, data)
            return
        }
        if (requestCode == SafBridge.REQUEST_THEME_SAVE) {
            SafBridge.onThemeFileSaved(this, resultCode, data)
            return
        }
        // Rune's own request codes (0x5255..0x5267) must keep reaching RuneActivity.
        super.onActivityResult(requestCode, resultCode, data)
    }
}
