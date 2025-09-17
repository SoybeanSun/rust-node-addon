use arboard::Clipboard;
use log::{error, info};
use std::error::Error;
use std::ptr;
use std::ffi::CStr;
use windows::Win32::System::Com::{CoCreateInstance, CoInitialize, CoUninitialize, CLSCTX_ALL};
use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationTextPattern,UIA_TextPatternId,UIA_ControlTypePropertyId,
    IUIAutomationElement,TreeScope_Descendants,UIA_ValuePatternId,IUIAutomationValuePattern,
};
use winapi::{
    um::winuser::{GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, GetWindowTextLengthA, GetWindowTextA, GetClassNameA,},
    um::processthreadsapi::OpenProcess,
    um::handleapi::CloseHandle,
    um::psapi::GetModuleBaseNameA,
    um::winnt::{PROCESS_VM_READ, PROCESS_QUERY_INFORMATION,},
    shared::windef::HWND,
};
use widestring::U16CString;
use std::thread;
use std::time::Duration;
use windows::Win32::Foundation::HWND as WindowsHWND;
use windows::core::{VARIANT, BSTR};
use serde::Serialize;
use serde_json::json;

// 定义返回结果的结构体
#[derive(Serialize)]
struct WindowInfo {
    process_name: String,
    url: String,
}

pub fn get_text() -> String {
    match get_text_by_automation() {
        Ok(text) => {
            if !text.is_empty() {
                return text;
            } else {
                info!("get_text_by_automation is empty");
            }
        }
        Err(err) => {
            error!("get_text_by_automation error:{}", err);
        }
    }
    info!("fallback to get_text_by_clipboard");
    match get_text_by_clipboard() {
        Ok(text) => {
            if !text.is_empty() {
                return text;
            } else {
                info!("get_text_by_clipboard is empty");
            }
        }
        Err(err) => {
            error!("get_text_by_automation error:{}", err);
        }
    }
    String::new()
}

fn get_text_by_automation() -> Result<String, Box<dyn Error>> {
    let _ = unsafe { CoInitialize(None) };
    let auto: IUIAutomation = unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_ALL) }?;
    let el = unsafe { auto.GetFocusedElement() }?;
    let res: IUIAutomationTextPattern = unsafe { el.GetCurrentPatternAs(UIA_TextPatternId) }?;
    let text_array = unsafe { res.GetSelection() }?;
    let length = unsafe { text_array.Length() }?;
    let mut target = String::new();
    for i in 0..length {
        let text = unsafe { text_array.GetElement(i) }?;
        let str = unsafe { text.GetText(-1) }?;
        let str = str.to_string();
        target.push_str(&str);
    }
    Ok(target.trim().to_string())
}

fn get_text_by_clipboard() -> Result<String, Box<dyn Error>> {
    let old_clipboard = (Clipboard::new()?.get_text(), Clipboard::new()?.get_image());

    if copy() {
        let new_text = Clipboard::new()?.get_text();
        let mut write_clipboard = Clipboard::new()?;

        match old_clipboard {
            (Ok(text), _) => {
                write_clipboard.set_text(text)?;
                if let Ok(new) = new_text {
                    Ok(new.trim().to_string())
                } else {
                    Err("New clipboard is not Text".into())
                }
            }
            (_, Ok(image)) => {
                write_clipboard.set_image(image)?;
                if let Ok(new) = new_text {
                    Ok(new.trim().to_string())
                } else {
                    Err("New clipboard is not Text".into())
                }
            }
            _ => {
                write_clipboard.clear()?;
                if let Ok(new) = new_text {
                    Ok(new.trim().to_string())
                } else {
                    Err("New clipboard is not Text".into())
                }
            }
        }
    } else {
        Err("Copy Failed".into())
    }
}

fn copy() -> bool {
    use enigo::{
        Direction::{Click, Press, Release},
        Enigo, Key, Keyboard, Settings,
    };
    let num_before = unsafe { GetClipboardSequenceNumber() };

    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    enigo.key(Key::Control, Release).unwrap();
    enigo.key(Key::Alt, Release).unwrap();
    enigo.key(Key::Shift, Release).unwrap();
    enigo.key(Key::Space, Release).unwrap();
    enigo.key(Key::Meta, Release).unwrap();
    enigo.key(Key::Tab, Release).unwrap();
    enigo.key(Key::Escape, Release).unwrap();
    enigo.key(Key::CapsLock, Release).unwrap();
    enigo.key(Key::C, Release).unwrap();
    enigo.key(Key::Control, Press).unwrap();
    enigo.key(Key::C, Click).unwrap();
    enigo.key(Key::Control, Release).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(100));
    let num_after = unsafe { GetClipboardSequenceNumber() };
    num_after != num_before
}

pub fn get_foreground_window_title() -> String {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return "无法获取前台窗口句柄".to_string();
    }

    let text_len = unsafe { GetWindowTextLengthW(hwnd) } as usize;
    if text_len == 0 {
        return "窗口标题为空或无法获取长度".to_string();
    }

    let mut buffer = vec![0u16; text_len + 1];
    let copied_len = unsafe {
        GetWindowTextW(
            hwnd,
            buffer.as_mut_ptr(),
            (text_len + 1) as i32
        )
    };

    if copied_len == 0 {
        return "无法读取窗口标题内容".to_string();
    }
    thread::sleep(Duration::from_secs(5));
    println!("window info: {}",  get_foreground_window_info());

    match U16CString::from_vec_with_nul(buffer) {
        Ok(u16_str) => u16_str.to_string_lossy().to_owned(),
        Err(e) => format!("标题转换失败: {}", e)
    }
}

// fn get_caret_screen_position() -> Option<(i32, i32)> {
//     unsafe {
//         let foreground_hwnd = GetForegroundWindow();
//         println!("当前活跃窗口句柄: {:?}", foreground_hwnd);
        
//         let mut point = winapi::shared::windef::POINT { x: 1, y: 0 };
//         let success = GetCaretPos(&mut point) != 0;
        
//         if success {
//             println!("point.x: {}", point.x);
//             Some((point.x, point.y))
//         } else {
//             println!("error--");
//             None
//         }
//     }
// }

pub fn get_foreground_window_info() -> String {
    unsafe {
        let hwnd = GetForegroundWindow();
        let address= String::new();
        if hwnd.is_null() {
            return r#"{"processName": "", "url": ""}"#.to_string();
        }
        
        let mut class_name = [0u8; 256];
        let class_len = GetClassNameA(hwnd, class_name.as_mut_ptr() as *mut i8, 255);
        if class_len == 0 {
            return r#"{"processName": "", "url": ""}"#.to_string();
        }
        let class_name = String::from_utf8_lossy(&class_name[..class_len as usize]);
        
        let text_len = GetWindowTextLengthA(hwnd);
        let mut window_text = vec![0u8; (text_len + 1) as usize];
        GetWindowTextA(hwnd, window_text.as_mut_ptr() as *mut i8, (text_len + 1) as i32);
        let window_text = String::from_utf8_lossy(&window_text[..text_len as usize]);
        
        println!("当前激活窗口: {} ({})", window_text, class_name);
        //判断是否为浏览器
        let is_browser = class_name.contains("Chrome_WidgetWin_1") || 
                       class_name.contains("Chrome_ChildWindow");      
        println!("is_chrome: {}", is_browser);  

        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
            
        let hprocess = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, 0, pid);
        if hprocess.is_null() {
            println!("hprocess is null");  
        }
            
        let mut module_name = [0i8; 256];
        let len = GetModuleBaseNameA(hprocess, ptr::null_mut(), module_name.as_mut_ptr(), 255) as usize;
        let process_name = CStr::from_ptr(&module_name[0])
            .to_str()
            .map(|s| s[..len].to_string())
            .unwrap_or_default();
            
        CloseHandle(hprocess);
        println!("process_name: {}", process_name);
        // 创建并序列化JSON
        let mut result = WindowInfo {
            process_name: process_name.clone(),
            url: address.clone(),
        };   
        if process_name.contains("chrome.exe") || process_name.contains("msedge.exe") {
            if let Some(url) = get_chrome_url(hwnd) {
                result.url = url;
                println!("Chrome URL: {}", address);
            } else {
                println!("无法获取Chrome URL");
            }
        }
         serde_json::to_string(&result).unwrap_or_else(|_| json!({
            "processName": "",
            "url": ""
        }).to_string())          
        // Some(())
    }
}

/// 从Chrome窗口获取URL（
unsafe fn get_chrome_url(hwnd: HWND) -> Option<String> {
    // 1. 确保COM在STA线程模型中初始化（Chrome等应用依赖STA）
    let com_init_result = windows::Win32::System::Com::CoInitializeEx(
        None,
        windows::Win32::System::Com::COINIT_APARTMENTTHREADED  // 使用STA线程模型
    );
    if com_init_result.is_err() {
        println!("COM初始化失败（STA线程模型）");
        return None;
    }
    let windows_hwnd = WindowsHWND(hwnd as isize);
    // 2. 初始化UI Automation
    let automation: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_ALL).ok()?;
    let root_element = automation.ElementFromHandle(windows_hwnd).ok()?;
    let edit_condition = automation.CreatePropertyCondition(
        UIA_ControlTypePropertyId,
        &VARIANT::from(50004), // 直接使用标准值 50004（UIA_EditControlTypeId）
        // 或者 VARIANT::from(UIA_EditControlTypeId.0) 如果可用
    ).ok()?;
    // 6. 查找地址栏控件
    let address_bar = root_element.FindFirst(TreeScope_Descendants, &edit_condition)
        .map_err(|e| {
            println!("查找地址栏失败: {:?}", e);
            e
        })
        .ok()?;
    
    let url_string = 
        read_with_value_pattern(&address_bar)
        .or_else(|| read_with_text_pattern(&address_bar))
        .ok_or_else(|| {
            println!("Value/Text接口均不支持，无法读取地址栏文本");
        }).ok()?;
    println!("获取地址为: {}", url_string);
    let url = extract_until_cn_com(url_string.clone());
    CoUninitialize();
    Some(url)
}

// 尝试用ValuePattern读取文本（适用于Edit控件）
unsafe fn read_with_value_pattern(element: &IUIAutomationElement) -> Option<String> {
    let pattern: IUIAutomationValuePattern = element.GetCurrentPatternAs(UIA_ValuePatternId).expect("REASON");
    let bstr_text: BSTR = pattern.CurrentValue().expect("REASON");
    let rust_str: String = bstr_text.to_string();  // 使用to_string()方法
    Some(rust_str)
}

// 尝试用TextPattern读取文本（适用于文本编辑控件）
unsafe fn read_with_text_pattern(element: &IUIAutomationElement) -> Option<String> {
    let pattern: IUIAutomationTextPattern = element.GetCurrentPatternAs(UIA_TextPatternId).expect("REASON");
    let text_range = pattern.DocumentRange().ok()?;  // 处理可能的错误
    let bstr_text: BSTR = text_range.GetText(-1).ok()?;  // 显式指定BSTR类型
    let rust_str: String = bstr_text.to_string();  // 使用to_string()方法
    Some(rust_str)
}

fn extract_until_cn_com(input: String) -> String {
    // 将 String 转为 &str 便于查找，避免所有权转移
    let s = input.as_str();
    
    // 查找 .cn 和 .com 最后出现的位置
    let cn_pos = s.rfind(".cn");
    let com_pos = s.rfind(".com");

    // 确定截取终点：取较靠后的后缀，计算到后缀结尾的长度
    let end_idx = match (cn_pos, com_pos) {
        (Some(cn), Some(com)) => {
            if cn > com { cn + 3 } // .cn 占3个字符（. + c + n）
            else { com + 4 } // .com 占4个字符（. + c + o + m）
        }
        (Some(cn), None) => cn + 3,
        (None, Some(com)) => com + 4,
        (None, None) => return String::new(), // 无匹配返回空字符串
    };

    // 截取内容并转为 String 返回（处理可能的截取越界，此处逻辑已确保 end_idx 合法）
    s.get(0..end_idx).unwrap_or("").to_string()
}
