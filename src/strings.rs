//! Central zh-CN UI copy. Views read every user-facing string from here so the interface
//! language lives in one catalogue.

use crate::files::FileError;

/// BCP 47 tag the app's interface and document text are marked with.
pub const LANG: &str = "zh-Hans-CN";
/// App title (window switcher, headless tree metadata).
pub const APP_TITLE: &str = "AMarkdown";
/// Accessible name of the preview/edit 「大纲」 button and the outline sheet title.
pub const OUTLINE: &str = "大纲";
/// Accessible name of the preview top bar's 「阅读」 button.
pub const READING: &str = "阅读";
/// Label and accessible name of the floating button that leaves reading mode.
pub const READING_EXIT: &str = "退出阅读";
/// Accessible name of the preview and edit top bars' 「查找」 buttons.
pub const FIND: &str = "查找";
/// Close action copy (outline sheet close button etc.).
pub const CLOSE: &str = "关闭";
/// Outline sheet empty state when the document has no top-level headings.
pub const OUTLINE_EMPTY: &str = "没有标题";
/// Accessible name of the outline sheet's heading list.
pub const OUTLINE_LIST: &str = "标题列表";
/// Accessible name of a `[TOC]` list rendered in the document preview.
pub const TOC_LIST: &str = "目录";
/// Help text on outline and `[TOC]` heading jump buttons.
pub const TOC_JUMP_HELP: &str = "点击跳转到标题";
/// Accessible name of the edit screen's inline find/replace landmark.
pub const FIND_TITLE: &str = "查找替换";
/// Accessible name of the query input.
pub const FIND_QUERY_LABEL: &str = "查找内容";
/// Placeholder of the query input.
pub const FIND_QUERY_PLACEHOLDER: &str = "查找";
/// Accessible name of the replacement input.
pub const FIND_REPLACE_LABEL: &str = "替换为";
/// Placeholder of the replacement input.
pub const FIND_REPLACE_PLACEHOLDER: &str = "替换为…";
/// Previous-match button copy and accessible name.
pub const FIND_PREV: &str = "上一个";
/// Next-match button copy and accessible name.
pub const FIND_NEXT: &str = "下一个";
/// Accessible name of the case-sensitivity toggle switch.
pub const FIND_CASE: &str = "区分大小写";
/// Visual glyph of the case-sensitivity toggle.
pub const FIND_CASE_GLYPH: &str = "Aa";
/// Accessible name of the find panel close button.
pub const FIND_CLOSE: &str = "关闭查找";
/// Replace-current-match button copy and accessible name.
pub const FIND_REPLACE: &str = "替换";
/// Replace-all-matches button copy and accessible name.
pub const FIND_REPLACE_ALL: &str = "全部替换";
/// Match status copy when a non-empty query has no matches.
pub const FIND_NO_MATCHES: &str = "无匹配";
/// Outline sheet statistics summary label: word count.
pub const STATS_WORDS: &str = "字数";
/// Outline sheet statistics summary label: character count including whitespace.
pub const STATS_CHARS: &str = "字符数（含空白）";
/// Outline sheet statistics summary label: character count excluding whitespace.
pub const STATS_CHARS_NO_SPACES: &str = "字符数（不含空白）";
/// Outline sheet statistics summary label: paragraph count.
pub const STATS_PARAGRAPHS: &str = "段落数";

/// Accessible name of the back button in the document top bar.
pub const BACK: &str = "返回";
/// Accessible name of the document top bar landmark.
pub const DOC_NAV: &str = "文档工具栏";
/// Accessible name of the edit screen's source card region.
pub const EDIT_CARD: &str = "源码卡片";
/// Accessible name of a content-tabs pill strip.
pub const TABLIST: &str = "内容标签";
/// Accessible name of the panel holding the selected tab's content.
pub const TAB_PANEL: &str = "标签内容";
/// Accessible name of an expanded fold block's content region.
pub const FOLD: &str = "折叠块";
/// Accessible description on a fold block's expand/collapse toggle row.
pub const FOLD_TOGGLE_HELP: &str = "点击展开或收起";
/// Label of the enhanced code block toggle that reveals lines hidden by `max-lines=N`.
pub const CODE_EXPAND: &str = "展开";
/// Label of the enhanced code block toggle that re-clips a `max-lines=N` block.
pub const CODE_COLLAPSE: &str = "收起";

/// Library page title and its accessibility heading name.
pub const LIB_TITLE: &str = "我的笔记";
/// Path pill under the library title.
pub const LIB_PATH: &str = "设备 · 我的笔记";
/// Display name of the host local-directory root in the directory manager.
pub const DEFAULT_ROOT_NAME: &str = "我的笔记";
/// Directory manager entry/sheet title and help copy.
pub const DIRECTORY: &str = "目录";
pub const DIRECTORY_HELP: &str = "管理已授权的笔记目录";
pub const DIRECTORY_ADD: &str = "添加目录";
pub const DIRECTORY_SWITCH: &str = "切换";
pub const DIRECTORY_SWITCH_HELP: &str = "切换到这个目录浏览笔记";
pub const DIRECTORY_REMOVE: &str = "移除";
pub const DIRECTORY_REMOVE_HELP: &str = "仅移除授权，不删除文件";
pub const DIRECTORY_REMOVE_NOTE: &str = "仅移除授权，不删除文件";
pub const DIRECTORY_ACTIVE: &str = "当前";
pub const DIRECTORY_EMPTY: &str = "还没有已授权的目录";
/// Accessible name of the library header landmark.
pub const LIB_NAV: &str = "文件库工具栏";
/// Accessible name of the library's main scroll region.
pub const LIB_MAIN: &str = "文件库内容";
/// Accessible name of the folder-gate's main scroll region.
pub const GATE_MAIN: &str = "文件夹授权";
/// Accessible name of the preview's main scroll region.
pub const PREVIEW_MAIN: &str = "文档预览";
/// Accessible name of the edit screen's main scroll region.
pub const EDIT_MAIN: &str = "源码编辑";
/// Name of the folder group that holds files sitting directly in the notes root.
pub const ROOT_GROUP: &str = "根目录";
/// Accessible marker on the check dot of the currently open file card.
pub const CURRENT_FILE: &str = "当前打开";
/// Library empty state (no notes anywhere in the root).
pub const LIB_EMPTY_TITLE: &str = "还没有笔记";
pub const LIB_EMPTY_BODY: &str = "把 Markdown 文件放进「我的笔记」文件夹，它们会显示在这里。";
/// Empty state inside one folder group that has no notes.
pub const FOLDER_EMPTY: &str = "这个文件夹还没有笔记";
/// Root listing failure state.
pub const LIB_ERROR_TITLE: &str = "无法读取文件夹";
pub const LIB_ERROR_MISSING: &str = "「我的笔记」文件夹不存在或已被移动。";
pub const LIB_ERROR_UNREADABLE: &str = "没有权限读取「我的笔记」文件夹。";
pub const LIB_ERROR_INVALID: &str = "「我的笔记」路径无效。";
/// One subfolder that could not be listed.
pub const FOLDER_ERROR: &str = "无法读取这个文件夹";
/// Transient banner shown when a file card cannot be opened.
pub const OPEN_ERROR_TITLE: &str = "无法打开文件";

/// Accessible name of the library header's primary round 「新建」 button.
pub const NEW: &str = "新建";
/// Label and placeholder of the library search field.
pub const SEARCH_NOTES: &str = "搜索笔记";
/// Accessible name of the search field's trailing clear button.
pub const CLEAR_SEARCH: &str = "清除搜索";
/// Search status copy when a non-empty query has no matching notes.
pub const NO_SEARCH_MATCHES: &str = "没有匹配的笔记";
/// Form dialog titles and header menu options share their canonical zh-CN copy.
pub const TITLE_NEW_NOTE: &str = "新建笔记";
pub const TITLE_NEW_FOLDER: &str = "新建文件夹";
pub const TITLE_RENAME_NOTE: &str = "重命名笔记";
pub const TITLE_RENAME_FOLDER: &str = "重命名文件夹";
pub const TITLE_DELETE_NOTE: &str = "删除笔记";
pub const TITLE_DELETE_FOLDER: &str = "删除文件夹";
pub const MENU_NEW_NOTE: &str = TITLE_NEW_NOTE;
pub const MENU_NEW_FOLDER: &str = TITLE_NEW_FOLDER;
pub const MENU_NEW_NOTE_HERE: &str = "在此新建笔记";
pub const MENU_NEW_FOLDER_HERE: &str = "在此新建文件夹";
pub const MENU_RENAME: &str = "重命名";
pub const DELETE: &str = "删除";
pub const MENU_DELETE: &str = DELETE;
/// Form dialog buttons and field label.
pub const CANCEL: &str = "取消";
pub const CREATE: &str = "创建";
pub const SAVE: &str = "保存";
pub const NAME_LABEL: &str = "名称";
/// Default unique names offered when creating notes/folders.
pub const DEFAULT_NOTE_NAME: &str = "未命名笔记";
pub const DEFAULT_FOLDER_NAME: &str = TITLE_NEW_FOLDER;
/// Form validation / inline action error copy.
pub const NAME_EMPTY: &str = "名称不能为空";
pub const NAME_INVALID: &str = "名称无效";
pub const FILE_EXISTS: &str = "同名文件已存在";
pub const FOLDER_EXISTS: &str = "同名文件夹已存在";
/// First-run onboarding shown when no 「我的笔记」 folder has been authorized yet.
pub const ONBOARD_TITLE: &str = "选择「我的笔记」文件夹";
pub const ONBOARD_BODY: &str =
    "笔记会保存在你选择的文件夹里。点下面的按钮，在系统文件选择器里选一个文件夹作为「我的笔记」。";
/// Revoked / unreachable folder prompt shown instead of the library.
pub const REVOKED_TITLE: &str = "无法访问「我的笔记」文件夹";
pub const REVOKED_BODY: &str =
    "之前选择的文件夹授权已失效，或文件夹已不存在。请重新选择「我的笔记」文件夹。";
/// Folder picker actions.
pub const PICK_FOLDER: &str = "选择文件夹";
pub const RESELECT_FOLDER: &str = "重新选择文件夹";
/// Button copy.
pub const RETRY: &str = "重试";
pub const DISMISS: &str = "知道了";

/// Accessible name of the Markdown source editor.
pub const EDITOR_LABEL: &str = "Markdown 源码";
/// Accessible name of the edit screen's selection formatting toolbar landmark.
pub const FORMAT_BAR: &str = "格式工具栏";
/// Formatting toolbar action labels and accessible help descriptions.
pub const FORMAT_BOLD: &str = "加粗";
pub const FORMAT_BOLD_DESC: &str = "用 ** 包裹选中文字";
pub const FORMAT_ITALIC: &str = "斜体";
pub const FORMAT_ITALIC_DESC: &str = "用 * 包裹选中文字";
pub const FORMAT_STRIKETHROUGH: &str = "删除线";
pub const FORMAT_STRIKETHROUGH_DESC: &str = "用 ~~ 包裹选中文字";
pub const FORMAT_INLINE_CODE: &str = "行内代码";
pub const FORMAT_INLINE_CODE_DESC: &str = "用反引号包裹选中文字";
pub const FORMAT_INLINE_MATH: &str = "行内公式";
pub const FORMAT_INLINE_MATH_DESC: &str = "用 $ 包裹选中文字";
pub const FORMAT_LINK: &str = "链接";
pub const FORMAT_LINK_DESC: &str = "为选中文字插入链接并选中地址占位符";
/// Default link text and URL placeholder inserted when formatting with an empty selection.
pub const FORMAT_LINK_TEXT: &str = "链接";
pub const FORMAT_LINK_URL: &str = "url";
pub const FORMAT_HEADING: &str = "标题";
pub const FORMAT_HEADING_DESC: &str = "在目标行首添加二级标题标记";
pub const FORMAT_QUOTE: &str = "引用块";
pub const FORMAT_QUOTE_DESC: &str = "在目标行首添加引用标记";
pub const FORMAT_BULLET_LIST: &str = "项目符号";
pub const FORMAT_BULLET_LIST_DESC: &str = "在目标行首添加无序列表标记";
pub const FORMAT_ORDERED_LIST: &str = "编号列表";
pub const FORMAT_ORDERED_LIST_DESC: &str = "为目标行添加连续编号";
pub const FORMAT_TASK_LIST: &str = "待办列表";
pub const FORMAT_TASK_LIST_DESC: &str = "在目标行首添加待办复选框";
/// Static hint above the source editor.
pub const EDIT_HINT: &str = "输入斜杠插入 12 种块：列表、表格、公式、图表、图片等";
/// The `/` keycap shown at the start of the editor hint line.
pub const EDIT_HINT_SLASH: &str = "/";
/// Accessible name of the preview screen's primary FAB that opens editing.
pub const EDIT: &str = "编辑";
/// Accessible name of the preview top bar button that opens the full-page Source editor.
pub const SOURCE: &str = "源码";
/// Accessible help on a custom block's whole-block 源码 button.
pub const CUSTOM_SOURCE_HELP: &str = "在整页源码编辑器中编辑这个块";
/// Accessible name of one custom block's visible 「源码」 button, distinct per block.
pub fn custom_source_label(ordinal: usize, kind: &str) -> String {
    format!("源码：{kind} {ordinal}")
}
/// Accessible name of the inline block source editor inside an active preview block.
pub const BLOCK_EDITOR_LABEL: &str = "块 Markdown 源码";
/// Accessible label of the live-rendered preview inside an active inline block editor.
pub const BLOCK_LIVE_PREVIEW: &str = "块实时渲染";
/// Visible muted caption above the active block's live re-render.
pub const BLOCK_LIVE_PREVIEW_HINT: &str = "实时渲染";
/// Button label that closes the active inline block editor and returns the block to rendered form.
pub const BLOCK_DONE: &str = "完成";
/// Accessible help on each clickable rendered block in instant preview.
pub const BLOCK_EDIT_HELP: &str = "点击编辑此块";
/// Visible placeholder for an empty document block in instant preview.
pub const BLOCK_EMPTY_HINT: &str = "空白文档，点击开始编辑";
/// Block-kind names used in instant-preview accessible labels.
pub const BLOCK_PARAGRAPH: &str = "段落";
pub const BLOCK_HEADING: &str = "标题";
pub const BLOCK_LIST: &str = "列表";
pub const BLOCK_TASK_LIST: &str = "待办列表";
pub const BLOCK_QUOTE: &str = "引用";
pub const BLOCK_CODE: &str = "代码块";
pub const BLOCK_TABLE: &str = "表格";
pub const BLOCK_MATH: &str = "数学公式";
pub const BLOCK_IMAGE: &str = "图片";
pub const BLOCK_TOC: &str = "目录";
/// Visible and accessible action that opens a `[TOC]` block's inline source editor.
pub const TOC_EDIT: &str = "编辑目录";
/// Help text on the `[TOC]` block source edit action.
pub const TOC_EDIT_HELP: &str = "点击编辑 [TOC] 源码";
pub const BLOCK_THEMATIC_BREAK: &str = "分割线";
pub const BLOCK_HTML: &str = "HTML 块";
pub const BLOCK_OTHER: &str = "内容块";
/// Accessible name of a clickable rendered block in instant preview, e.g. `编辑块 1：标题`.
pub fn edit_block_label(ordinal: usize, kind: &str) -> String {
    format!("编辑块 {ordinal}：{kind}")
}
/// Visible/accessible heading of the active inline block editor card.
pub fn editing_block_label(ordinal: usize, kind: &str) -> String {
    format!("正在编辑块 {ordinal}：{kind}")
}
/// Title and accessible name of the slash command palette.
pub const PALETTE_TITLE: &str = "插入块";
/// Accessible name of the round `/` button that opens the slash command palette.
pub const PALETTE_OPEN: &str = "插入块";
/// Slash palette group headers.
pub const PALETTE_GROUP_UPSTREAM: &str = "上游块";
pub const PALETTE_GROUP_MARKDOWN: &str = "标准 Markdown";
/// Slash palette command names, syntax tokens and accessible descriptions.
pub const PALETTE_TABS_NAME: &str = "内容标签";
pub const PALETTE_TABS_DESC: &str = "用标签页收拢多组清单或步骤";
pub const PALETTE_TABS_SYNTAX: &str = "tabs";
pub const PALETTE_FOLD_NAME: &str = "折叠块";
pub const PALETTE_FOLD_DESC: &str = "默认收起的补充备注，点开看全文";
pub const PALETTE_FOLD_SYNTAX: &str = "fold";
pub const PALETTE_CODE_NAME: &str = "增强代码块";
pub const PALETTE_CODE_DESC: &str = "带文件名与高亮行的围栏代码";
pub const PALETTE_CODE_SYNTAX: &str = "rust";
pub const PALETTE_IMAGE_NAME: &str = "嵌入图片";
pub const PALETTE_IMAGE_DESC: &str = "从相册选图或粘贴图片，以内嵌图片写入文档";
pub const PALETTE_IMAGE_SYNTAX: &str = "image";
pub const PALETTE_UNORDERED_LIST_NAME: &str = "无序列表";
pub const PALETTE_UNORDERED_LIST_DESC: &str = "用短横线列出并列要点";
pub const PALETTE_UNORDERED_LIST_SYNTAX: &str = "- ";
pub const PALETTE_ORDERED_LIST_NAME: &str = "有序列表";
pub const PALETTE_ORDERED_LIST_DESC: &str = "用连续编号列出步骤";
pub const PALETTE_ORDERED_LIST_SYNTAX: &str = "1. ";
pub const PALETTE_TASK_LIST_NAME: &str = "任务列表";
pub const PALETTE_TASK_LIST_DESC: &str = "带复选框的待办清单";
pub const PALETTE_TASK_LIST_SYNTAX: &str = "- [ ] ";
pub const PALETTE_QUOTE_NAME: &str = "引用";
pub const PALETTE_QUOTE_DESC: &str = "缩进强调一段引文";
pub const PALETTE_QUOTE_SYNTAX: &str = "> ";
pub const PALETTE_TABLE_NAME: &str = "表格";
pub const PALETTE_TABLE_DESC: &str = "插入两行两列的标准表格";
pub const PALETTE_TABLE_SYNTAX: &str = "| --- |";
pub const PALETTE_DIVIDER_NAME: &str = "分割线";
pub const PALETTE_DIVIDER_DESC: &str = "用横线分隔上下内容";
pub const PALETTE_DIVIDER_SYNTAX: &str = "---";
pub const PALETTE_MATH_NAME: &str = "数学公式";
pub const PALETTE_MATH_DESC: &str = "插入独立成块的 LaTeX 公式";
pub const PALETTE_MATH_SYNTAX: &str = "$$";
pub const PALETTE_MERMAID_NAME: &str = "Mermaid 图表";
pub const PALETTE_MERMAID_DESC: &str = "插入可渲染的 Mermaid 流程图";
pub const PALETTE_MERMAID_SYNTAX: &str = "mermaid";
/// Default Markdown alt text for embedded images when the source has no usable file name.
pub const IMAGE_ALT_DEFAULT: &str = "图片";
/// Upstream content-tabs group with two marked-heading tabs, inserted by the palette command.
/// The `|` headings and list bodies are document sample content.
pub const SNIPPET_TABS: &str =
    "\n\n<!-- tabs -->\n# | 标签一\n- 内容一\n\n# | 标签二\n- 内容二\n<!-- /tabs -->\n";
/// Upstream fold group with a bold summary and a short body, inserted by the palette command.
pub const SNIPPET_FOLD: &str =
    "\n\n<!-- fold -->\n**补充备注…**\n\n展开查看补充说明。\n<!-- /fold -->\n";
/// Standard enhanced code fence with a filename title and a highlighted line.
pub const SNIPPET_CODE: &str =
    "\n\n```rust title=\"demo.rs\" {1}\nfn main() {\n    println!(\"hi\");\n}\n```\n";
/// Standard Markdown templates inserted by the expanded palette commands.
pub const SNIPPET_UNORDERED_LIST: &str = "\n\n- 列表项\n";
pub const SNIPPET_ORDERED_LIST: &str = "\n\n1. 列表项\n";
pub const SNIPPET_TASK_LIST: &str = "\n\n- [ ] 待办事项\n";
pub const SNIPPET_QUOTE: &str = "\n\n> 引用\n";
pub const SNIPPET_TABLE: &str =
    "\n\n| 名称 | 说明 |\n| --- | --- |\n| 项目一 | 内容一 |\n| 项目二 | 内容二 |\n";
pub const SNIPPET_DIVIDER: &str = "\n\n---\n\n";
pub const SNIPPET_MATH: &str = "\n\n$$\nE = mc^2\n$$\n";
pub const SNIPPET_MERMAID: &str = "\n\n```mermaid\ngraph TD\n  A[开始] --> B[结束]\n```\n";
/// Non-blocking editor error when a chosen/pasted image cannot be decoded or encoded.
pub const IMAGE_ERROR_INVALID: &str = "无法嵌入图片：文件已损坏或格式不受支持。";
/// Non-blocking editor error when a valid image cannot be compressed under the size cap.
pub const IMAGE_ERROR_TOO_LARGE: &str = "无法嵌入图片：图片过大，无法压缩到上限以内。";
/// Non-blocking editor error when the system image picker could not be launched.
pub const IMAGE_ERROR_PICKER: &str = "无法打开系统相册选择器。";
/// Non-blocking editor error when the chosen image URI could not be read.
pub const IMAGE_ERROR_READ: &str = "无法读取所选图片文件。";
/// Non-blocking editor error when background image encoding exceeds its bounded deadline.
pub const IMAGE_ERROR_TIMEOUT: &str = "无法嵌入图片：处理超时。";
/// Non-blocking folder-gate error when the system folder picker could not be launched.
pub const FOLDER_PICK_ERROR: &str = "无法打开文件夹选择器，请稍后重试。";
/// Non-blocking folder-gate error when the system refused persistable folder permission.
pub const FOLDER_PERMISSION_ERROR: &str = "系统未授予文件夹读写授权，请重新选择文件夹。";
/// Label of the edit screen's primary FAB that returns to the rendered preview.
pub const PREVIEW: &str = "预览";
/// Autosave status copy: a debounced write is pending.
pub const SAVING: &str = "保存中…";
/// Save status copy: the latest source is on disk.
pub const SAVED: &str = "已保存";
/// Save status copy: autosave is off and the in-memory draft differs from disk.
pub const UNSAVED: &str = "有未保存更改";
/// Exit prompt shown when leaving a dirty document with autosave disabled.
pub const UNSAVED_TITLE: &str = "未保存的修改";
pub const UNSAVED_BODY: &str = "当前文档有未保存的修改，是否保存？";
pub const DISCARD: &str = "不保存";
/// Help text for the explicit manual-save action.
pub const SAVE_HELP: &str = "立即保存当前文档";
/// Non-blocking confirmation after an explicit manual save succeeds.
pub const SAVED_MANUAL: &str = "已保存";
/// Autosave status copy: the last write failed.
pub const SAVE_FAILED: &str = "保存失败";
/// Accessible name of the retry action shown next to a failed autosave.
pub const RETRY_SAVE: &str = "重试保存";
/// Fallback display name when an external file-manager URI has no readable display name.
pub const EXTERNAL_FALLBACK_NAME: &str = "外部文件.md";
/// Non-blocking alert when an external document URI cannot be read or is not valid UTF-8.
pub const EXTERNAL_OPEN_READ_FAILED: &str = "无法读取外部 Markdown 文件。";
/// Non-blocking alert when an external document exceeds the 32 MiB read cap.
pub const EXTERNAL_OPEN_TOO_LARGE: &str = "无法打开外部文件：文件过大，无法读取。";
/// Non-blocking alert when the file manager hands over a non-Markdown file.
pub const EXTERNAL_OPEN_UNSUPPORTED: &str = "只能打开 Markdown 文件（.md / .markdown）。";
/// Non-blocking alert when the external document could not be activated for opening.
pub const EXTERNAL_OPEN_FAILED: &str = "无法打开外部文件。";

/// Accessible name/help of the library header's round 「设置」 gear button and the settings
/// dialog title.
pub const SETTINGS: &str = "设置";
pub const SETTINGS_HELP: &str = "打开外观与文档设置";
/// Settings dialog section headings and option labels.
pub const SETTINGS_APPEARANCE: &str = "外观";
pub const APPEARANCE_SYSTEM: &str = "跟随系统";
pub const APPEARANCE_LIGHT: &str = "浅色";
pub const APPEARANCE_DARK: &str = "深色";
pub const SETTINGS_DOCUMENT_FONT: &str = "文档字体";
pub const FONT_STANDARD: &str = "标准";
pub const FONT_LARGE: &str = "大";
pub const FONT_EXTRA_LARGE: &str = "特大";
pub const SETTINGS_WRAP: &str = "换行";
pub const WRAP_CODE_LABEL: &str = "代码块自动换行";
pub const SETTINGS_SAVE: &str = "保存";
pub const AUTOSAVE_LABEL: &str = "自动保存";
pub const AUTOSAVE_HELP: &str = "编辑停止后自动写入磁盘；关闭时请使用「保存」按钮或退出时确认";
/// Theme motion settings section, intensity radios and the four protection switches.
pub const SETTINGS_MOTION: &str = "主题动效";
pub const SETTINGS_MOTION_NOTE: &str =
    "仅 featured 内置主题在预览与阅读中显示装饰动效；编辑器、设置与缩略图保持静态。";
pub const MOTION_GENTLE: &str = "轻柔（Gentle）";
pub const MOTION_FULL: &str = "完整（Full）";
pub const MOTION_OFF: &str = "关闭（Off）";
pub const MOTION_RESPECT_REDUCED: &str = "尊重系统减弱动态效果";
pub const MOTION_RESPECT_REDUCED_HELP: &str = "系统开启减弱动态效果时保持主题装饰静止";
pub const MOTION_PAUSE_TYPING: &str = "输入时暂停动效";
pub const MOTION_PAUSE_TYPING_HELP: &str = "停止输入 1.5 秒后恢复主题动效";
pub const MOTION_PAUSE_BACKGROUND: &str = "后台时暂停动效";
pub const MOTION_PAUSE_BACKGROUND_HELP: &str = "窗口失去焦点或进入后台时暂停主题动效";
pub const MOTION_DISABLE_LARGE_FILES: &str = "大文件禁用动效";
pub const MOTION_DISABLE_LARGE_FILES_HELP: &str = "文档达到 64 KiB 或 30,000 字符时保持静态";

/// Settings entry that opens the theme selector sheet, and the theme selector sheet title.
pub const THEME: &str = "主题";
pub const SETTINGS_THEME_HELP: &str = "选择浅色与深色主题";
/// Theme selector group headings; light and dark slots each list matching-category presets.
pub const THEME_GROUP_LIGHT: &str = "浅色";
pub const THEME_GROUP_DARK: &str = "深色";
/// Built-in 书房 preset display names.
pub const THEME_STUDY_LIGHT: &str = "书房浅色";
pub const THEME_STUDY_DARK: &str = "书房深色";
/// Upstream theme display names (fixed snapshot, matching upstream Themes docs).
pub const THEME_AYU_LIGHT: &str = "Ayu Light";
pub const THEME_CATPPUCCIN_LATTE: &str = "Catppuccin Latte";
pub const THEME_EVERFOREST_LIGHT: &str = "Everforest Light";
pub const THEME_GITBOOK_TEAL: &str = "GitBook Teal";
pub const THEME_GRAPHITE_LIGHT: &str = "Graphite Light";
pub const THEME_GRUVBOX_LIGHT: &str = "Gruvbox Light";
pub const THEME_PINE_INK: &str = "松风明月";
pub const THEME_ROSE_PINE_DAWN: &str = "Rosé Pine Dawn";
pub const THEME_SOLARIZED_LIGHT: &str = "Solarized Light";
pub const THEME_TOKYO_NIGHT_LIGHT: &str = "Tokyo Night Light";
pub const THEME_ULYSSES_LIGHT: &str = "Ulysses Light";
/// Featured light themes added with the remaining 16 featured themes (ticket 09).
pub const THEME_BEGONIA_LETTER: &str = "海棠花笺";
pub const THEME_AIRMAIL: &str = "晴空航邮";
pub const THEME_SAKURA_BREEZE: &str = "落樱春信";
pub const THEME_MOONLIT_SAKURA: &str = "月下樱笺";
pub const THEME_PLANETARY_ATLAS: &str = "行星图志";
pub const THEME_KONOHA_DAWN: &str = "木叶初晴";
pub const THEME_KONOHA_SCROLL: &str = "木叶忍卷";
pub const THEME_VIOLET_DIARY: &str = "暮紫日记";
pub const THEME_AYU_DARK: &str = "Ayu Dark";
pub const THEME_AYU_MIRAGE: &str = "Ayu Mirage";
pub const THEME_CADMIUM_DARK: &str = "Cadmium Dark";
pub const THEME_CATPPUCCIN_MOCHA: &str = "Catppuccin Mocha";
pub const THEME_CYBERDREAM: &str = "cyberdream";
pub const THEME_DRACULA: &str = "Dracula";
pub const THEME_EVERFOREST_DARK: &str = "Everforest Dark";
pub const THEME_GRUVBOX_DARK: &str = "Gruvbox Dark";
pub const THEME_HORIZON_DARK: &str = "Horizon Dark";
pub const THEME_KANAGAWA: &str = "Kanagawa";
pub const THEME_MATERIAL_DARK: &str = "Material Dark";
pub const THEME_MONOKAI_PRO: &str = "Monokai Pro";
pub const THEME_NIGHTFOX: &str = "Nightfox";
pub const THEME_NORD: &str = "Nord";
pub const THEME_ONE_DARK: &str = "One Dark";
pub const THEME_OXOCARBON_DARK: &str = "Oxocarbon Dark";
pub const THEME_PALENIGHT: &str = "Palenight";
pub const THEME_ROSE_PINE: &str = "Rosé Pine";
pub const THEME_ROSE_PINE_MOON: &str = "Rosé Pine Moon";
pub const THEME_SOLARIZED_DARK: &str = "Solarized Dark";
pub const THEME_SYNTHWAVE_84: &str = "Synthwave '84";
pub const THEME_TOKYO_NIGHT: &str = "Tokyo Night";
pub const THEME_TOKYO_NIGHT_STORM: &str = "Tokyo Night Storm";
/// Featured dark themes added with the remaining 16 featured themes (ticket 09).
pub const THEME_NIGHT_ORBIT: &str = "星轨夜航";
pub const THEME_GRAND_THEATRE: &str = "鎏金剧场";
pub const THEME_CELESTIAL_PLANET: &str = "赤曜行星";
pub const THEME_SPIRAL_GALAXY: &str = "星河旋臂";
pub const THEME_AKATSUKI_NIGHT: &str = "晓夜鸦影";
pub const THEME_SPIRAL_NIGHT: &str = "旋臂之夜";
pub const THEME_ZODIAC_COSMOS: &str = "星辰十二宫";
pub const THEME_AKATSUKI_MOON: &str = "晓月写轮";
/// Check-mark glyph on the theme card currently selected in its category slot.
pub const THEME_CHECK: &str = "✓";
/// Trailing affordance glyph on the settings 「主题」 entry row.
pub const THEME_ENTRY_GLYPH: &str = "›";

/// Theme selector custom-theme actions and theme editor sheet copy.
pub const THEME_COPY_CURRENT: &str = "从当前主题复制";
pub const THEME_COPY_CURRENT_HELP: &str = "复制当前主题并继承浅色或深色类别";
pub const THEME_NEW_BLANK: &str = "新建空白";
pub const THEME_NEW_BLANK_HELP: &str = "新建空白自定义主题并选择浅色或深色类别";
pub const THEME_EDITOR_TITLE: &str = "主题编辑器";
pub const THEME_EDITOR_CATEGORY: &str = "类别";
pub const THEME_EDITOR_PREVIEW: &str = "实时预览";
pub const THEME_EDITOR_PREVIEW_LABEL: &str = "主题实时示例卡";
pub const THEME_EDITOR_CONTRAST: &str = "对比度警告";
pub const THEME_EDITOR_PALETTE: &str = "语义色";
pub const THEME_EDITOR_SYNTAX: &str = "语法高亮";
pub const THEME_EDITOR_RESET: &str = "恢复默认";
pub const THEME_DEFAULT_NAME: &str = "未命名主题";
pub const THEME_DELETE_TITLE: &str = "删除主题";
pub const THEME_DELETE_CONFIRM: &str = "确认删除";
pub const THEME_WRITE_FAILED: &str = "设置写入失败，主题已在当前会话中生效。";

/// Accessible names of a custom theme card's edit/delete actions.
pub fn theme_edit_label(name: &str) -> String {
    format!("编辑主题：{name}")
}
pub fn theme_delete_label(name: &str) -> String {
    format!("删除主题：{name}")
}
/// Visible category summary inside the theme editor for copy/edit modes.
pub fn theme_category_label(category: &str) -> String {
    format!("{THEME_EDITOR_CATEGORY}：{category}")
}
/// Confirmation body before deleting a custom theme.
pub fn theme_delete_body(name: &str) -> String {
    format!("确定删除自定义主题「{name}」吗？删除当前主题后会回退到同类别书房主题。")
}
/// `副本` suffix (numbered for further collisions) used for copied/imported custom theme names.
pub fn theme_copy_suffix(ordinal: usize) -> String {
    if ordinal == 1 {
        " 副本".to_owned()
    } else {
        format!(" 副本 {ordinal}")
    }
}

/// Shared custom-theme name validation copy.
pub const THEME_NAME_EMPTY: &str = "主题名称不能为空";
pub const THEME_NAME_UNTRIMMED: &str = "主题名称不能以空白开头或结尾";
pub const THEME_NAME_CONTROL: &str = "主题名称不能包含控制字符";
pub const THEME_NAME_TOO_LONG: &str = "主题名称不能超过 64 个字符";
pub const THEME_NAME_DUPLICATE: &str = "同类别中已存在同名主题";

/// Inline validation copy for one invalid palette/syntax colour field.
pub fn theme_color_required(label: &str) -> String {
    format!("{label}颜色不能为空，请输入不透明 #rrggbb。")
}
pub fn theme_color_invalid(label: &str) -> String {
    format!("{label}颜色格式无效，请输入不透明 #rrggbb（例如 #1a2b3c）。")
}

/// Theme JSON file import/export actions, notices and strict validation errors.
pub const THEME_IMPORT: &str = "导入主题";
pub const THEME_IMPORT_HELP: &str = "从本地 JSON 文件导入自定义主题";
pub const EXPORT: &str = "导出";
pub fn theme_export_label(name: &str) -> String {
    format!("导出主题：{name}")
}
pub fn theme_imported(name: &str) -> String {
    format!("已导入主题「{name}」")
}
pub fn theme_exported(name: &str) -> String {
    format!("已导出主题「{name}」")
}
pub const THEME_IMPORT_PICKER_UNAVAILABLE: &str = "无法打开系统文件选择器";
pub const THEME_IMPORT_READ_FAILED: &str = "无法读取所选主题文件";
pub const THEME_EXPORT_PICKER_UNAVAILABLE: &str = "无法打开系统文件保存窗口";
pub const THEME_EXPORT_FAILED: &str = "无法保存主题文件";
pub const THEME_EXPORT_WRITE_FAILED: &str = "无法写入主题文件";
pub const THEME_FILE_TOO_LARGE: &str = "主题文件过大（上限 64 KiB）";
pub const THEME_FILE_INVALID_UTF8: &str = "主题文件不是有效的 UTF-8 文本";
pub fn theme_file_invalid_json(line: usize, col: usize) -> String {
    format!("主题文件不是有效的 JSON（第 {line} 行，第 {col} 列）")
}
pub const THEME_FILE_NOT_OBJECT: &str = "主题文件顶层必须是 JSON 对象";
pub fn theme_file_duplicate_field(field: &str) -> String {
    format!("主题文件包含重复字段：{field}")
}
pub fn theme_file_missing_field(field: &str) -> String {
    format!("主题文件缺少字段：{field}")
}
pub fn theme_file_unknown_field(field: &str) -> String {
    format!("主题文件包含未知字段：{field}")
}
pub fn theme_file_wrong_type(field: &str) -> String {
    format!("主题文件字段类型无效：{field}")
}
pub fn theme_file_unsupported_schema(value: &str) -> String {
    format!("主题文件格式标识不受支持：{value}")
}
pub fn theme_file_unsupported_version(version: u64) -> String {
    format!("不支持的主题文件版本：{version}（仅支持版本 1）")
}
pub fn theme_file_invalid_category(value: &str) -> String {
    format!("主题文件类别无效：{value}（仅支持 light 或 dark）")
}
pub const THEME_FILE_ID_EMPTY: &str = "主题文件 ID 不能为空";
pub const THEME_FILE_ID_TOO_LONG: &str = "主题文件 ID 不能超过 64 字节";
pub const THEME_FILE_ID_SHAPE: &str = "主题文件 ID 不能包含空白或控制字符，且不能有首尾空白";
pub const THEME_FILE_ID_RESERVED: &str = "主题文件 ID 不能使用内置主题 ID";
pub fn theme_file_invalid_name(reason: &str) -> String {
    format!("主题文件名称无效：{reason}")
}
pub fn theme_file_invalid_color(field: &str, label: &str) -> String {
    format!("主题文件颜色无效：{field}（{label}），仅支持不透明 #rrggbb")
}

/// Live contrast warnings and healthy status in the theme editor.
pub const THEME_CONTRAST_TEXT_WARNING: &str =
    "文字对比度偏低：部分文字与背景的可读性不足，仍可保存与应用。";
pub const THEME_CONTRAST_BORDER_WARNING: &str =
    "边框对比度偏低：边框与纸面的区分度不足，仍可保存与应用。";
pub const THEME_CONTRAST_OK: &str = "文字与边框对比度良好";

/// 13 StudyPalette semantic colour field labels in token order.
pub const THEME_COLOR_CANVAS: &str = "画布";
pub const THEME_COLOR_PAPER: &str = "纸面";
pub const THEME_COLOR_INK: &str = "正文";
pub const THEME_COLOR_MUTED: &str = "次级文字";
pub const THEME_COLOR_BORDER: &str = "边框";
pub const THEME_COLOR_ACCENT: &str = "强调";
pub const THEME_COLOR_ACCENT_SURFACE: &str = "强调表面";
pub const THEME_COLOR_ON_ACCENT: &str = "强调上文字";
pub const THEME_COLOR_CODE_BG: &str = "代码背景";
pub const THEME_COLOR_CODE_INK: &str = "代码正文";
pub const THEME_COLOR_CODE_MUTED: &str = "代码次级";
pub const THEME_COLOR_CODE_HIGHLIGHT: &str = "代码高亮";
pub const THEME_COLOR_DIFF_REMOVED: &str = "删除背景";
pub const THEME_COLOR_LABELS: [&str; 13] = [
    THEME_COLOR_CANVAS,
    THEME_COLOR_PAPER,
    THEME_COLOR_INK,
    THEME_COLOR_MUTED,
    THEME_COLOR_BORDER,
    THEME_COLOR_ACCENT,
    THEME_COLOR_ACCENT_SURFACE,
    THEME_COLOR_ON_ACCENT,
    THEME_COLOR_CODE_BG,
    THEME_COLOR_CODE_INK,
    THEME_COLOR_CODE_MUTED,
    THEME_COLOR_CODE_HIGHLIGHT,
    THEME_COLOR_DIFF_REMOVED,
];

/// 17 ThemeSyntaxPalette colour field labels in token order.
pub const THEME_SYNTAX_KEYWORD: &str = "关键字";
pub const THEME_SYNTAX_STRING: &str = "字符串";
pub const THEME_SYNTAX_NUMBER: &str = "数字";
pub const THEME_SYNTAX_COMMENT: &str = "注释";
pub const THEME_SYNTAX_TYPE: &str = "类型";
pub const THEME_SYNTAX_FUNCTION: &str = "函数";
pub const THEME_SYNTAX_PROPERTY: &str = "属性";
pub const THEME_SYNTAX_PUNCTUATION: &str = "标点";
pub const THEME_SYNTAX_INSERTED: &str = "新增";
pub const THEME_SYNTAX_DELETED: &str = "删除";
pub const THEME_SYNTAX_PARAMETER: &str = "参数";
pub const THEME_SYNTAX_HEADING: &str = "标题";
pub const THEME_SYNTAX_LINK: &str = "链接";
pub const THEME_SYNTAX_OPERATOR: &str = "运算符";
pub const THEME_SYNTAX_REGEX: &str = "正则";
pub const THEME_SYNTAX_ATTRIBUTE: &str = "标记属性";
pub const THEME_SYNTAX_VARIABLE: &str = "变量";
pub const THEME_SYNTAX_LABELS: [&str; 17] = [
    THEME_SYNTAX_KEYWORD,
    THEME_SYNTAX_STRING,
    THEME_SYNTAX_NUMBER,
    THEME_SYNTAX_COMMENT,
    THEME_SYNTAX_TYPE,
    THEME_SYNTAX_FUNCTION,
    THEME_SYNTAX_PROPERTY,
    THEME_SYNTAX_PUNCTUATION,
    THEME_SYNTAX_INSERTED,
    THEME_SYNTAX_DELETED,
    THEME_SYNTAX_PARAMETER,
    THEME_SYNTAX_HEADING,
    THEME_SYNTAX_LINK,
    THEME_SYNTAX_OPERATOR,
    THEME_SYNTAX_REGEX,
    THEME_SYNTAX_ATTRIBUTE,
    THEME_SYNTAX_VARIABLE,
];

/// Fixed sample card copy (heading, body, muted text, accent button, link, list, code block).
pub const THEME_SAMPLE_HEADING: &str = "示例标题";
pub const THEME_SAMPLE_BODY: &str = "这是一段正文示例，展示纸面与墨色的可读效果。";
pub const THEME_SAMPLE_MUTED: &str = "次级说明文字，用于时间与状态提示。";
pub const THEME_SAMPLE_ACCENT_BUTTON: &str = "强调按钮";
pub const THEME_SAMPLE_BADGE: &str = "强调表面示例";
pub const THEME_SAMPLE_LINK: &str = "示例链接";
pub const THEME_SAMPLE_LIST_1: &str = "• 列表项一：提纲";
pub const THEME_SAMPLE_LIST_2: &str = "• 列表项二：正文";
pub const THEME_SAMPLE_CODE_HEADER: &str = "代码块示例";
pub const THEME_SAMPLE_CODE_MUTED: &str = "代码次级说明";
pub const THEME_SAMPLE_CODE_KEYWORD: &str = "fn";
pub const THEME_SAMPLE_CODE_FUNCTION: &str = "render";
pub const THEME_SAMPLE_CODE_PUNCTUATION: &str = "()";
pub const THEME_SAMPLE_CODE_PARAMETER: &str = "palette";
pub const THEME_SAMPLE_CODE_TYPE: &str = "Theme";
pub const THEME_SAMPLE_CODE_VARIABLE: &str = "color";
pub const THEME_SAMPLE_CODE_OPERATOR: &str = "=";
pub const THEME_SAMPLE_CODE_STRING: &str = "\"书房\"";
pub const THEME_SAMPLE_CODE_NUMBER: &str = "42";
pub const THEME_SAMPLE_CODE_PROPERTY: &str = "property";
pub const THEME_SAMPLE_CODE_ATTRIBUTE: &str = "@标记";
pub const THEME_SAMPLE_CODE_REGEX: &str = "/theme/";
pub const THEME_SAMPLE_CODE_COMMENT: &str = "// 注释";
pub const THEME_SAMPLE_CODE_HEADING: &str = "# 标题";
pub const THEME_SAMPLE_CODE_LINK: &str = "[链接]";
pub const THEME_SAMPLE_CODE_INSERTED: &str = "+ 新增";
pub const THEME_SAMPLE_CODE_DELETED: &str = "- 删除";
pub const THEME_SAMPLE_DIFF: &str = "删除行示例";

/// Accessible name/help of the preview/edit top bar's round 「分享」 button.
pub const SHARE: &str = "分享";
pub const SHARE_HELP: &str = "复制或分享 Markdown";
/// Share sheet title, target file name label, actions and transient notices.
pub const SHARE_SHEET_TITLE: &str = "分享文档";
pub const COPY_MARKDOWN: &str = "复制 Markdown";
pub const SHARE_MARKDOWN: &str = "分享 Markdown";
pub const COPIED_MARKDOWN: &str = "已复制 Markdown";
pub const COPY_FAILED_MARKDOWN: &str = "无法复制 Markdown";
pub const SHARE_FAILED: &str = "无法打开系统分享";

/// Count label of a folder group header, e.g. `2 个文件`.
pub fn folder_count(count: usize) -> String {
    format!("{count} 个文件")
}

/// Search results status, e.g. `2 个匹配`.
pub fn search_match_count(count: usize) -> String {
    format!("{count} 个匹配")
}

/// Accessible name of a note/folder row's trailing action button.
pub fn action_label(name: &str) -> String {
    format!("操作：{name}")
}

/// Accessible name of a directory manager row's switch action.
pub fn directory_switch_label(name: &str) -> String {
    format!("切换到「{name}」")
}

/// Accessible name of a directory manager row's remove action.
pub fn directory_remove_label(name: &str) -> String {
    format!("移除「{name}」")
}

/// Accessible heading name of a real folder row; a real folder named `根目录` is qualified by
/// its path and kind so it cannot be confused with the virtual root group heading.
pub fn folder_heading_label(name: &str, rel_dir: &str) -> String {
    if name == ROOT_GROUP {
        format!("{rel_dir}（文件夹）")
    } else {
        name.to_owned()
    }
}

/// Accessible action name of a real folder row (distinct from the virtual root group's
/// `操作：根目录` when the real folder itself is named `根目录`).
pub fn folder_action_label(name: &str, rel_dir: &str) -> String {
    if name == ROOT_GROUP {
        format!("操作：{rel_dir}（文件夹）")
    } else {
        action_label(name)
    }
}

/// Accessible name of an expanded folder's collapse toggle.
pub fn collapse_folder(name: &str) -> String {
    format!("收起文件夹：{name}")
}

/// Collision-safe collapse toggle name for a real folder row.
pub fn collapse_folder_in(rel_dir: &str, name: &str) -> String {
    if name == ROOT_GROUP {
        format!("收起文件夹：{rel_dir}（文件夹）")
    } else {
        collapse_folder(name)
    }
}

/// Accessible name of a collapsed folder's expand toggle.
pub fn expand_folder(name: &str) -> String {
    format!("展开文件夹：{name}")
}

/// Collision-safe expand toggle name for a real folder row.
pub fn expand_folder_in(rel_dir: &str, name: &str) -> String {
    if name == ROOT_GROUP {
        format!("展开文件夹：{rel_dir}（文件夹）")
    } else {
        expand_folder(name)
    }
}

/// Default unique note name for the 1-based `ordinal` (`未命名笔记`, `未命名笔记 2`, …).
pub fn default_note_name(ordinal: usize) -> String {
    numbered_default(DEFAULT_NOTE_NAME, ordinal)
}

/// Default unique folder name for the 1-based `ordinal` (`新建文件夹`, `新建文件夹 2`, …).
pub fn default_folder_name(ordinal: usize) -> String {
    numbered_default(DEFAULT_FOLDER_NAME, ordinal)
}

fn numbered_default(base: &str, ordinal: usize) -> String {
    if ordinal <= 1 {
        base.to_owned()
    } else {
        format!("{base} {ordinal}")
    }
}

/// Delete-confirmation body for a note.
pub fn delete_note_body(name: &str) -> String {
    format!("确定删除「{name}」吗？此操作不可撤销。")
}

/// Delete-confirmation body for a folder, warning that all nested content is deleted recursively.
pub fn delete_folder_body(name: &str) -> String {
    format!(
        "确定删除文件夹「{name}」及其中的所有内容吗？文件夹内的全部笔记和子文件夹会被递归删除，此操作不可撤销。"
    )
}

/// Search-result card metadata: relative folder path plus normal size/date (and autosave status
/// when the card is the currently open note).
pub fn search_file_meta(
    folder: &str,
    size: u64,
    date: Option<&str>,
    current_status: Option<&str>,
) -> String {
    match current_status {
        Some(status) => format!("{folder} · {}", current_file_meta(size, date, status)),
        None => format!("{folder} · {}", file_meta(size, date)),
    }
}

/// Human-readable size metadata, e.g. `660 B` or `2.8 KB`.
pub fn size_label(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if (bytes as f64) < MB {
        format!("{:.1} KB", bytes as f64 / KB)
    } else {
        format!("{:.1} MB", bytes as f64 / MB)
    }
}

/// Metadata line of a file card: size plus modification date when known.
pub fn file_meta(size: u64, date: Option<&str>) -> String {
    let size = size_label(size);
    match date {
        Some(date) => format!("{size} · {date}"),
        None => size,
    }
}

/// Metadata line of the currently open file card: size, date (when known) and autosave status.
pub fn current_file_meta(size: u64, date: Option<&str>, status: &str) -> String {
    format!("{} · {status}", file_meta(size, date))
}

/// Sub-info in the preview meta row: root-relative path, real document size and word count.
pub fn preview_meta(rel_path: &str, bytes: usize, words: usize) -> String {
    format!(
        "{rel_path} · {} · {}",
        size_label(bytes as u64),
        word_count(words)
    )
}

/// Compact word count shown in preview metadata and summary copy, e.g. `12 字`.
pub fn word_count(words: usize) -> String {
    format!("{words} 字")
}

/// Accessible/readable label+value text for one statistics summary entry.
pub fn stat_entry(label: &str, value: &str) -> String {
    format!("{label}：{value}")
}

/// Find panel match status, e.g. `2/5` for the second of five matches (1-based).
pub fn find_match_status(current: usize, total: usize) -> String {
    format!("{}/{}", current.saturating_add(1).min(total.max(1)), total)
}

/// Accessible name of an enhanced code block: its filename (when given) and language.
pub fn code_block_label(language: &str, title: Option<&str>) -> String {
    match title.map(str::trim).filter(|title| !title.is_empty()) {
        Some(title) => format!("{title} · {language} 代码块"),
        None => format!("{language} 代码块"),
    }
}

/// Single shared error→reason copy mapping used by file-open and folder-list messages.
pub fn file_error_reason(err: FileError) -> &'static str {
    match err {
        FileError::InvalidName => "路径无效",
        FileError::NotFound => "文件不存在或已被移动",
        FileError::AlreadyExists => "同名文件或文件夹已存在",
        FileError::Unreadable => "没有读取权限或文件已损坏",
        FileError::PermissionLost => "文件夹授权已失效，请重新选择文件夹",
        FileError::Unwritable => "无法写入文件",
        FileError::TooLarge => "文件过大，无法读取",
    }
}

/// Message shown when opening a file card failed.
pub fn open_error(name: &str, err: FileError) -> String {
    format!("无法读取「{name}」：{}。", file_error_reason(err))
}

/// Message shown when a subfolder could not be listed.
pub fn folder_error(err: FileError) -> String {
    format!("{FOLDER_ERROR}：{}。", file_error_reason(err))
}

/// Message shown when the notes root itself could not be listed.
pub fn library_error(err: FileError) -> &'static str {
    match err {
        FileError::InvalidName => LIB_ERROR_INVALID,
        FileError::NotFound => LIB_ERROR_MISSING,
        FileError::Unreadable => LIB_ERROR_UNREADABLE,
        FileError::PermissionLost => REVOKED_BODY,
        FileError::AlreadyExists | FileError::Unwritable | FileError::TooLarge => {
            LIB_ERROR_UNREADABLE
        }
    }
}

/// Message shown on the folder gate when picking or persisting a folder failed.
pub fn folder_pick_error(err: crate::root::FolderError) -> &'static str {
    match err {
        crate::root::FolderError::PickerFailed => FOLDER_PICK_ERROR,
        crate::root::FolderError::PermissionDenied => FOLDER_PERMISSION_ERROR,
    }
}
