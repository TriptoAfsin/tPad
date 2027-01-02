//! One icon set: 16 point box, 1.5 point round strokes.
use rune::Icon;
macro_rules! icons { ($($id:ident $name:literal $d:literal)*) => { $(pub static $id: Icon = Icon { name: concat!("tpad-", $name), view: 16.0,
    body: concat!(r#"<path d=""#, $d, r#"" stroke="currentColor" stroke-width="1.4" fill="none" stroke-linecap="round" stroke-linejoin="round"/>"#) };)* } }
icons! {
    MENUBAR "menubar" "M3.8 2.8H12.2A1.5 1.5 0 0 1 13.7 4.3V11.7A1.5 1.5 0 0 1 12.2 13.2H3.8A1.5 1.5 0 0 1 2.3 11.7V4.3A1.5 1.5 0 0 1 3.8 2.8ZM2.3 6.3H13.7M4.6 4.6H5.8M7.4 4.6H8.6"
    PLUS "plus" "M8 3.5V12.5M3.5 8H12.5"
    MINUS "minus" "M3.5 8H12.5"
    CLOSE "close" "M4.5 4.5L11.5 11.5M11.5 4.5L4.5 11.5"
    HISTORY "history" "M2.8 8A5.2 5.2 0 1 0 4.4 4.2L2.8 5.6M2.8 2.8V5.6H5.6M8 5.2V8L10 9.4"
    SHELF "shelf" "M3.8 2.8H12.2A1.5 1.5 0 0 1 13.7 4.3V11.7A1.5 1.5 0 0 1 12.2 13.2H3.8A1.5 1.5 0 0 1 2.3 11.7V4.3A1.5 1.5 0 0 1 3.8 2.8ZM6.3 2.8V13.2"
    TABS "tabs" "M3.8 2.8H12.2A1.5 1.5 0 0 1 13.7 4.3V11.7A1.5 1.5 0 0 1 12.2 13.2H3.8A1.5 1.5 0 0 1 2.3 11.7V4.3A1.5 1.5 0 0 1 3.8 2.8ZM2.3 6.2H13.7M7.5 2.8V6.2"
    SETTINGS "settings" "M2.5 5H8.2M11.8 5H13.5M2.5 11H4.2M7.8 11H13.5M10 3.2A1.8 1.8 0 1 1 10 6.8A1.8 1.8 0 1 1 10 3.2M6 9.2A1.8 1.8 0 1 1 6 12.8A1.8 1.8 0 1 1 6 9.2"
    SEARCH "search" "M7 2.8A4.2 4.2 0 1 1 7 11.2A4.2 4.2 0 1 1 7 2.8M10.2 10.2L13.2 13.2"
    PIN "pin" "M5.8 2.5H10.2M6.3 2.5V6.5L4.5 9H11.5L9.7 6.5V2.5M8 9V13.5"
    CUT "cut" "M4.5 9.5A1.8 1.8 0 1 1 4.5 13.1A1.8 1.8 0 1 1 4.5 9.5M11.5 9.5A1.8 1.8 0 1 1 11.5 13.1A1.8 1.8 0 1 1 11.5 9.5M5.5 9.8L11 2.8M10.5 9.8L5 2.8"
    COPY "copy" "M6.8 5.5H12A1.3 1.3 0 0 1 13.3 6.8V12A1.3 1.3 0 0 1 12 13.3H6.8A1.3 1.3 0 0 1 5.5 12V6.8A1.3 1.3 0 0 1 6.8 5.5ZM3.5 10.3A.9 .9 0 0 1 2.7 9.4V4A1.3 1.3 0 0 1 4 2.7H9.4A.9 .9 0 0 1 10.3 3.5"
    PASTE "paste" "M6 3.8H4.5A1.2 1.2 0 0 0 3.3 5V12.2A1.2 1.2 0 0 0 4.5 13.4H11.5A1.2 1.2 0 0 0 12.7 12.2V5A1.2 1.2 0 0 0 11.5 3.8H10M6 2.6H10V5H6Z"
    ALL "all" "M3 5V3.8A.8 .8 0 0 1 3.8 3H5M11 3H12.2A.8 .8 0 0 1 13 3.8V5M13 11V12.2A.8 .8 0 0 1 12.2 13H11M5 13H3.8A.8 .8 0 0 1 3 12.2V11M5.5 6.5H10.5M5.5 9.5H10.5"
    UP "up" "M4 10L8 6L12 10"
    DOWN "down" "M4 6L8 10L12 6"
    CASE "case" "M1.8 12L5 4L8.2 12M2.9 9.4H7.1M13.8 7V12M13.8 9.5A2.2 2.4 0 1 1 9.4 9.5A2.2 2.4 0 1 1 13.8 9.5"
    WORD "word" "M2.5 4V12M13.5 4V12M5 10.5V5.5L8 10.5L11 5.5V10.5"
    GHOST "ghost" "M3.5 13V7.5A4.5 4.5 0 0 1 12.5 7.5V13L11 11.8L9.5 13L8 11.8L6.5 13L5 11.8ZM6.3 7.3V7.4M9.7 7.3V7.4"
    DIFF "diff" "M5 2.5V9M2.8 6.5H7.2M2.8 12.5H7.2M10.5 3V13M13.5 6.5H12.5M13.5 9.5H12.5"
    BESIDE "beside" "M3.5 3H12.5A1 1 0 0 1 13.5 4V12A1 1 0 0 1 12.5 13H3.5A1 1 0 0 1 2.5 12V4A1 1 0 0 1 3.5 3ZM8 3V13"
    LINK "link" "M6.8 9.2A2.6 2.6 0 0 0 10.5 9.2L12.7 7A2.6 2.6 0 0 0 9 3.3L8.2 4.1M9.2 6.8A2.6 2.6 0 0 0 5.5 6.8L3.3 9A2.6 2.6 0 0 0 7 12.7L7.8 11.9"
    OPEN "open" "M9.5 3H13V6.5M13 3L7.5 8.5M11.5 9.5V12A1 1 0 0 1 10.5 13H4A1 1 0 0 1 3 12V5.5A1 1 0 0 1 4 4.5H6.5"
    NOTE "note" "M9.5 2.5H4.5A1.2 1.2 0 0 0 3.3 3.7V12.3A1.2 1.2 0 0 0 4.5 13.5H11.5A1.2 1.2 0 0 0 12.7 12.3V5.7ZM9.5 2.5V5.7H12.7M8 7.5V11.5M6 9.5H10"
    LINES "lines" "M3 4H13M3 7H10M3 10H13M3 13H8"
    SORT "sort" "M4.5 3V13M2.5 11L4.5 13L6.5 11M9 4H13.5M9 8H12.3M9 12H11"
    REVERSE "reverse" "M5 13V3.5M3 5.5L5 3.5L7 5.5M11 3V12.5M9 10.5L11 12.5L13 10.5"
    DEDUPE "dedupe" "M3 4H13M3 7H13M3 11H6.5M10 9.5L13 12.5M13 9.5L10 12.5"
    BLANK "blank" "M3 3.5H13M3 12.5H13M3 8H4.5M7.3 8H8.7M11.5 8H13"
    TRIM "trim" "M3 4H8.5M3 8H8.5M3 12H8.5M13.5 8H11M12 6.5L10.5 8L12 9.5"
    JOIN "join" "M3 4H13M3 12H7M13 4V8.5A1.5 1.5 0 0 1 11.5 10H9.5M11 8.5L9.5 10L11 11.5"
    CONVERT "convert" "M3 6.5A5.2 5.2 0 0 1 12.5 5.5M12.8 2.8V5.7H9.9M13 9.5A5.2 5.2 0 0 1 3.5 10.5M3.2 13.2V10.3H6.1"
    BRACES "braces" "M6 2.8C4 2.8 4.8 6.2 4.3 7.2C4 7.8 3 8 3 8C3 8 4 8.2 4.3 8.8C4.8 9.8 4 13.2 6 13.2M10 2.8C12 2.8 11.2 6.2 11.7 7.2C12 7.8 13 8 13 8C13 8 12 8.2 11.7 8.8C11.2 9.8 12 13.2 10 13.2"
    MINIFY "minify" "M2.5 8H6M4.5 6L6.5 8L4.5 10M13.5 8H10M11.5 6L9.5 8L11.5 10M8 3.5V12.5"
    ENCODE "encode" "M4.5 7.2H11.5A1 1 0 0 1 12.5 8.2V12.3A1 1 0 0 1 11.5 13.3H4.5A1 1 0 0 1 3.5 12.3V8.2A1 1 0 0 1 4.5 7.2ZM5.5 7.2V5.2A2.5 2.5 0 0 1 10.5 5.2V7.2"
    DECODE "decode" "M4.5 7.2H11.5A1 1 0 0 1 12.5 8.2V12.3A1 1 0 0 1 11.5 13.3H4.5A1 1 0 0 1 3.5 12.3V8.2A1 1 0 0 1 4.5 7.2ZM5.5 7.2V5.2A2.5 2.5 0 0 1 10.2 4.2"
    MARKDOWN "markdown" "M2.8 3.8H13.2A1 1 0 0 1 14.2 4.8V11.2A1 1 0 0 1 13.2 12.2H2.8A1 1 0 0 1 1.8 11.2V4.8A1 1 0 0 1 2.8 3.8ZM4 10V6L5.8 8.2L7.6 6V10M11 6V10M9.5 8.5L11 10L12.5 8.5"
    BOLD "bold" "M5 3H8.6A2.4 2.4 0 0 1 8.6 7.8H5ZM5 7.8H9.3A2.6 2.6 0 0 1 9.3 13H5Z"
    ITALIC "italic" "M7 3H11.5M4.5 13H9M9.5 3L6.5 13"
    CODE "code" "M5.5 4.5L2 8L5.5 11.5M10.5 4.5L14 8L10.5 11.5"
    QUOTE "quote" "M3.5 3.5V12.5M6.5 5H13M6.5 8H13M6.5 11H10.5"
    CHECK "check" "M4 2.8H12A1.2 1.2 0 0 1 13.2 4V12A1.2 1.2 0 0 1 12 13.2H4A1.2 1.2 0 0 1 2.8 12V4A1.2 1.2 0 0 1 4 2.8ZM5.3 8.2L7.2 10L10.8 6.2"
    CLOCK "clock" "M8 2.6A5.4 5.4 0 1 1 8 13.4A5.4 5.4 0 1 1 8 2.6M8 5V8L10 9.3"
    RENAME "rename" "M10.5 3.3L12.7 5.5L6 12.2L3.2 12.8L3.8 10ZM9 4.8L11.2 7"
    FOLDER "folder" "M2.5 12V4.5A1 1 0 0 1 3.5 3.5H6.2L7.7 5H12.5A1 1 0 0 1 13.5 6V12A1 1 0 0 1 12.5 13H3.5A1 1 0 0 1 2.5 12Z"
    OTHERS "others" "M6.5 5.5H12.5A1 1 0 0 1 13.5 6.5V12.5A1 1 0 0 1 12.5 13.5H6.5A1 1 0 0 1 5.5 12.5V6.5A1 1 0 0 1 6.5 5.5ZM8 8L11 11M11 8L8 11M2.5 10.5V3.5A1 1 0 0 1 3.5 2.5H10.5"
    RIGHT "right" "M3 3V13M6 8H13M10.5 5.5L13 8L10.5 10.5"
    SPEED "speed" "M3.5 4L7.5 8L3.5 12M8.5 4L12.5 8L8.5 12"
    MOUSE "mouse" "M8 2.3A3.9 3.9 0 0 1 11.9 6.2V9.8A3.9 3.9 0 0 1 4.1 9.8V6.2A3.9 3.9 0 0 1 8 2.3ZM8 5V7.4"
    SPELL "spell" "M2.5 9.5L5.2 3L7.9 9.5M3.4 7.3H7M7.5 11.5L9.7 13.5L13.7 8.5"
    BOOK "book" "M4.5 2.8H12.5V13.2H4.5A1.3 1.3 0 0 1 3.2 11.9V4.1A1.3 1.3 0 0 1 4.5 2.8ZM3.2 11.9A1.3 1.3 0 0 1 4.5 10.6H12.5M8 5V8.4M6.3 6.7H9.7"
    UPPER "upper" "M1.5 12L4.6 4L7.7 12M2.6 9.3H6.6M8.3 12L11.4 4L14.5 12M9.4 9.3H13.4"
    LOWER "lower" "M6.8 6.5V12M6.8 9.3A2.3 2.7 0 1 1 2.2 9.3A2.3 2.7 0 1 1 6.8 9.3M13.8 6.5V12M13.8 9.3A2.3 2.7 0 1 1 9.2 9.3A2.3 2.7 0 1 1 13.8 9.3"
    CAMEL "camel" "M2 12C2 7 3.5 5 5 5C6.8 5 6.8 9 8 9C9.2 9 9.2 5 11 5C12.5 5 14 7 14 12"
    SNAKE "snake" "M2.5 5.5H6M10 5.5H13.5M6.3 12H9.7"
    SUN "sun" "M8 5.3A2.7 2.7 0 1 1 8 10.7A2.7 2.7 0 1 1 8 5.3M8 1.8V3M8 13V14.2M1.8 8H3M13 8H14.2M3.6 3.6L4.5 4.5M11.5 11.5L12.4 12.4M3.6 12.4L4.5 11.5M11.5 4.5L12.4 3.6"
    KEYS "keys" "M3 4.2H13A1.2 1.2 0 0 1 14.2 5.4V10.6A1.2 1.2 0 0 1 13 11.8H3A1.2 1.2 0 0 1 1.8 10.6V5.4A1.2 1.2 0 0 1 3 4.2ZM4.6 6.8V6.9M6.9 6.8V6.9M9.1 6.8V6.9M11.4 6.8V6.9M5.5 9.4H10.5"
    RESIZE "resize" "M9.5 3H13V6.5M13 3L9 7M6.5 13H3V9.5M3 13L7 9"
    INFO "info" "M8 2.6A5.4 5.4 0 1 1 8 13.4A5.4 5.4 0 1 1 8 2.6M8 7.4V10.8M8 5.1V5.2"
    TICK "tick" "M3.5 8.5L6.5 11.5L12.5 5"
    TRASH "trash" "M3 4.5H13M6.3 4.5V3.2A.7 .7 0 0 1 7 2.5H9A.7 .7 0 0 1 9.7 3.2V4.5M4.3 4.5L4.9 12.5A1 1 0 0 0 5.9 13.5H10.1A1 1 0 0 0 11.1 12.5L11.7 4.5M6.8 7V11M9.2 7V11"
    LEFT "left" "M13 3V13M10 8H3M5.5 5.5L3 8L5.5 10.5"
    CLOSEALL "closeall" "M3.5 3.5L9 9M9 3.5L3.5 9M12.8 6V11.3A1.5 1.5 0 0 1 11.3 12.8H6"
    DOTS "dots" "M3.0 8A.5 .5 0 1 1 4.0 8A.5 .5 0 1 1 3.0 8M7.5 8A.5 .5 0 1 1 8.5 8A.5 .5 0 1 1 7.5 8M12.0 8A.5 .5 0 1 1 13.0 8A.5 .5 0 1 1 12.0 8"
    GLASS "glass" "M8 2.5A5.5 5.5 0 1 1 8 13.5A5.5 5.5 0 1 1 8 2.5M8 2.5V13.5M8 5.5H12.9M8 8H13.5M8 10.5H12.9"
    TOP "top" "M3 2.8H13M8 13.2V5.8M4.8 9L8 5.8L11.2 9"
    PRINT "print" "M4.8 6V2.8H11.2V6M4.8 11.5H3.5A1 1 0 0 1 2.5 10.5V7A1 1 0 0 1 3.5 6H12.5A1 1 0 0 1 13.5 7V10.5A1 1 0 0 1 12.5 11.5H11.2M4.8 9.5H11.2V13.2H4.8Z"
    PATTERN "pattern" "M10.5 2.8V8.8M7.9 4.3L13.1 7.3M13.1 4.3L7.9 7.3M3.5 11.5H5.5V13.2H3.5Z"
    WITHIN "within" "M3.5 2.8H2.5V13.2H3.5M12.5 2.8H13.5V13.2H12.5M5.5 5.5H10.5M5.5 8H10.5M5.5 10.5H8.5"
    INDENT "indent" "M3 3.5H13M8 6.5H13M8 9.5H13M3 12.5H13M3 6.3L5 8L3 9.7"
    KEBAB "kebab" "M2.5 8H5M7 8H9M11 8H13.5"
}

/// The picture for a menu row, by its label, so a row can't ship without one.
pub fn for_menu(label: &str) -> Option<&'static Icon> {
    Some(match label {
        "Search Google" => &SEARCH, "New note from selection" => &NOTE, "Copy as" | "Duplicate" | "Copy path" | "Copy link" => &COPY,
        "Code block" | "Code" | "Language" => &CODE, "One line" | "Join into one" => &JOIN, "JSON string" | "Format JSON" => &BRACES,
        "Change case" | "Title Case" => &CASE, "UPPERCASE" => &UPPER, "lowercase" => &LOWER, "camelCase" => &CAMEL, "snake_case" => &SNAKE, "kebab-case" => &KEBAB,
        "Lines" => &LINES, "Sort" => &SORT, "Reverse" => &REVERSE, "Remove duplicates" => &DEDUPE, "Remove blank lines" => &BLANK, "Trim line ends" => &TRIM,
        "Convert" => &CONVERT, "Minify JSON" => &MINIFY, "Encode Base64" | "Encode for URL" => &ENCODE, "Decode Base64" | "Decode from URL" => &DECODE,
        "Markdown" => &MARKDOWN, "Bold" => &BOLD, "Italic" => &ITALIC, "Link" => &LINK, "Quote" => &QUOTE, "Checklist" => &CHECK,
        "Insert date and time" => &CLOCK, "Pin" | "Unpin" | "Pin note" | "Unpin note" => &PIN, "Remember this note" | "Don't remember this note" => &GHOST,
        "Rename" => &RENAME, "Reopen" => &OPEN, "Delete for good" => &TRASH, "Open recent" => &HISTORY, "Clear this list" => &TRASH, "Print" => &PRINT, "Comment lines" => &CODE, "Show in Explorer" | "Show in Finder" | "Show in folder" => &FOLDER, "Open link" => &OPEN, "Close" => &CLOSE, "Close others" => &OTHERS,
        "Close to the right" => &RIGHT, "Close those below" => &DOWN, "Close to the left" => &LEFT, "Close those above" => &UP, "Close all" | "Close all but pinned" => &CLOSEALL, "New note" => &NOTE, "Reopen closed note" => &HISTORY, "Cut" => &CUT, "Copy" => &COPY, "Paste" => &PASTE, "Select all" => &ALL, "Customise this menu" | "Settings" => &SETTINGS, "Customise the tab bar" => &TABS, "Always on top" => &TOP, "History" => &HISTORY, "About tPad" => &INFO, "Add to dictionary" => &BOOK, "Open beside" => &BESIDE, "Compare" | "Compare with current note" | "Compare with saved file" | "Compare with clipboard" => &DIFF, _ => return None,
    })
}
