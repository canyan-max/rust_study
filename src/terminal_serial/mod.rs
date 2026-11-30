mod ui;

use self::ui::PortMenuAction;
use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{self, Clear, ClearType},
};
use std::time::Duration;

pub fn serial_log_run(port_name: &str, buard: u32) {
    let mut port = match serialport::new(port_name, buard)
        .timeout(Duration::from_millis(100))
        .open()
    {
        Ok(valid) => valid,
        Err(error) => {
            eprintln!("open serial port :{} error reason :{}", port_name, error);
            return;
        }
    };
    eprintln!("已打开 {}，波特率 {}，等待数据…", port_name, buard);
    let mut serial_buf: Vec<u8> = vec![0; 2048];
    let mut filtered = Vec::with_capacity(serial_buf.len());
    let mut skip_next = false;

    loop {
        if let Ok(true) = event::poll(Duration::ZERO) {
            if let Ok(Event::Key(key)) = event::read() {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('c' | 'C') => {
                            if let Err(error) =
                                execute!(std::io::stdout(), Clear(ClearType::All), MoveTo(0, 0))
                            {
                                eprintln!("清屏失败：{error}");
                            }
                        }
                        KeyCode::Esc => break,
                        _ => {}
                    }
                }
            }
        }
        match port.read(serial_buf.as_mut_slice()) {
            Ok(count) => {
                filtered.clear();
                for &byte in &serial_buf[..count] {
                    if skip_next {
                        skip_next = false;
                    } else if byte == 0xFF {
                        skip_next = true;
                    } else {
                        filtered.push(byte);
                    }
                }
                if !filtered.is_empty() {
                    print!("{}", String::from_utf8_lossy(&filtered));
                }
            }
            Err(error) => {
                if error.kind() == std::io::ErrorKind::TimedOut {
                    continue;
                }
                eprintln!("串口读取失败：{}", error);
                break;
            }
        }
    }
}

pub fn serial_task_run() {
    if let Err(error) = terminal::enable_raw_mode() {
        eprintln!("无法开启按键模式：{error}");
        return;
    }
    if let Err(error) = execute!(std::io::stdout(), Clear(ClearType::All), MoveTo(0, 0)) {
        eprintln!("清屏失败：{error}");
    }
    ui::draw_head_memu();
    let (_, menu_top) = crossterm::cursor::position().unwrap_or((0, 0));
    let buard_table: [u32; 2] = [9600, 115200];
    loop {
        let ports = match serialport::available_ports() {
            Ok(ports) => ports,
            Err(error) => {
                eprintln!("扫描串口失败：{error}");
                break;
            }
        };

        match ui::serial_slect_port_memu(&ports, menu_top) {
            PortMenuAction::Refresh => {
                ui::draw_refresh_menu(&ports, menu_top);
                continue;
            }
            PortMenuAction::Cancel => break,
            PortMenuAction::Selected(port_index) => {
                if let Some(buard_index) = ui::serial_slect_buard_memu(&buard_table) {
                    serial_log_run(&ports[port_index].port_name, buard_table[buard_index]);
                }
                break;
            }
        }
    }

    if let Err(error) = terminal::disable_raw_mode() {
        eprintln!("恢复终端失败：{error}");
    }
}

pub fn serial_log_thread_run() {
    let handle = std::thread::spawn(move || {
        // serial_run(&name_port, buard);
        serial_task_run();
    });
    handle.join().expect("串口线程发生了panic");
}
