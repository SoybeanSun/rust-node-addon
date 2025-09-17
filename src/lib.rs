#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
use crate::linux::get_text as _get_text;
#[cfg(target_os = "macos")]
use crate::macos::get_text as _get_text;
#[cfg(target_os = "windows")]
use crate::windows::get_text as _get_text;
use crate::windows::get_foreground_window_title as _get_foreground_window_title;
use crate::windows::get_foreground_window_info as _get_foreground_window_info;


use napi_derive::napi;

/// Get the text selected by the cursor
///
/// Return empty string if no text is selected or error occurred
pub fn get_text() -> String {
    _get_text().trim().to_owned()
}

pub fn get_focus_window_title() ->String {
    _get_foreground_window_title().trim().to_owned()
}

pub fn get_focus_window_info() ->String {
    _get_foreground_window_info().trim().to_owned()
}

/// N-API binding for Node.js to get selected text
#[napi]
pub fn get_selected_text() -> String{
 get_text()
}
#[napi]
pub fn get_foreground_window_info() -> String{
    get_focus_window_info()
}

#[cfg(test)]
mod tests {
    use super::get_text;
    // use super::get_focus_window_title;
    use super::get_focus_window_info;
    
    #[test]
    fn it_works() {
        println!("window info: {}", get_focus_window_info());
        println!("Selected text: {}", get_text());
    }

}
