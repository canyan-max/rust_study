use crossterm::style::Stylize;
use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{Clear, ClearType},
};
pub enum PortMenuAction {
    Selected(usize),
    Refresh,
    Cancel,
}

pub fn draw_head_memu() {
    println!(
        r#"
        ██╗      ██████╗  ██████╗     ███████╗███████╗██╗     ███████╗
        ██║     ██╔═══██╗██╔════╝     ██╔════╝██╔════╝██║     ██╔════╝
        ██║     ██║   ██║██║  ███╗    ███████╗█████╗  ██║     █████╗
        ██║     ██║   ██║██║   ██║    ╚════██║██╔══╝  ██║     ██╔══╝
        ███████╗╚██████╔╝╚██████╔╝    ███████║███████╗███████╗██║
        ╚══════╝ ╚═════╝  ╚═════╝     ╚══════╝╚══════╝╚══════╝╚═╝
    "#
    );
    println!("  ↑↓ Select Port | Enter Confirm | R Rescan | Esc Cancel");
}

pub fn draw_refresh_menu(port_buffer: &[serialport::SerialPortInfo], menu_top: u16) {
    let line_count = port_buffer.len().max(1);

    for row in 0..line_count {
        if let Err(error) = execute!(
            std::io::stdout(),
            MoveTo(0, menu_top.saturating_add(row as u16)),
            Clear(ClearType::CurrentLine)
        ) {
            eprintln!("清理菜单失败：{error}");
            return;
        }
    }
}

fn draw_port_menu(port_buffer: &[serialport::SerialPortInfo], select: usize, menu_top: u16) {
    let line_count = port_buffer.len().max(1);
    for row in 0..line_count {
        if let Err(error) = execute!(
            std::io::stdout(),
            MoveTo(0, menu_top.saturating_add(row as u16)),
            Clear(ClearType::CurrentLine)
        ) {
            eprintln!("清理菜单失败：{error}");
            return;
        }
    }

    if let Err(error) = execute!(std::io::stdout(), MoveTo(0, menu_top)) {
        eprintln!("移动到菜单位置失败：{error}");
        return;
    }

    if port_buffer.is_empty() {
        println!("未找到串口，插入设备后按 R 重试。");
        return;
    }

    for (index, port) in port_buffer.iter().enumerate() {
        if select == index {
            println!(
                "{}",
                format!("====>>>port_name:{} port_index:{}", port.port_name, index).green()
            );
        } else {
            println!("port_name:{} port_index:{}", port.port_name, index);
        }
    }
}

fn draw_buard_menu(buard_buffer: &[u32], select: usize, menu_top: u16) {
    let line_count = buard_buffer.len().max(1);
    for row in 0..line_count {
        if let Err(error) = execute!(
            std::io::stdout(),
            MoveTo(0, menu_top.saturating_add(row as u16)),
            Clear(ClearType::CurrentLine)
        ) {
            eprintln!("清理菜单失败：{error}");
            return;
        }
    }

    if let Err(error) = execute!(std::io::stdout(), MoveTo(0, menu_top)) {
        eprintln!("移动到菜单位置失败：{error}");
        return;
    }

    for (index, buard) in buard_buffer.iter().enumerate() {
        if select == index {
            println!(
                "{}",
                format!("====>>>baud_rate:{} baud_index:{}", buard, index).green()
            );
        } else {
            println!("baud_rate:{} baud_index:{}", buard, index);
        }
    }
}

pub fn serial_slect_port_memu(
    port_buffer: &[serialport::SerialPortInfo],
    menu_top: u16,
) -> PortMenuAction {
    let mut select: usize = 0;
    draw_port_menu(port_buffer, select, menu_top);
    loop {
        if let Ok(Event::Key(key)) = event::read() {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Up if !port_buffer.is_empty() => {
                        select = select.saturating_sub(1);
                        draw_port_menu(port_buffer, select, menu_top);
                    }
                    KeyCode::Down if !port_buffer.is_empty() => {
                        if select + 1 < port_buffer.len() {
                            select += 1;
                        }
                        draw_port_menu(port_buffer, select, menu_top);
                    }
                    KeyCode::Char('r' | 'R') => {
                        return PortMenuAction::Refresh;
                    }
                    KeyCode::Enter if !port_buffer.is_empty() => {
                        break;
                    }
                    KeyCode::Esc => {
                        return PortMenuAction::Cancel;
                    }
                    _ => {}
                }
            }
        }
    }
    println!("选中串口：{}", port_buffer[select].port_name);
    PortMenuAction::Selected(select)
}

pub fn serial_slect_buard_memu(buard_buffer: &[u32]) -> Option<usize> {
    if buard_buffer.is_empty() {
        return None;
    }
    let mut select: usize = 0;
    let (_, menu_top) = crossterm::cursor::position().unwrap_or((0, 0));
    draw_buard_menu(buard_buffer, select, menu_top);
    loop {
        if let Ok(Event::Key(key)) = event::read() {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Up => {
                        if select == 0 {
                            select = 0;
                        } else {
                            select -= 1;
                        }
                        draw_buard_menu(buard_buffer, select, menu_top);
                    }
                    KeyCode::Down => {
                        if select >= buard_buffer.len() - 1 {
                            select = buard_buffer.len() - 1;
                        } else {
                            select += 1;
                        }
                        draw_buard_menu(buard_buffer, select, menu_top);
                    }
                    KeyCode::Enter => {
                        break;
                    }
                    KeyCode::Esc => {
                        return None;
                    }
                    _ => {}
                }
            }
        }
    }
    Some(select)
}
