use crossbeam_channel::{unbounded, Receiver, Sender};
use nix::sys::signal::{self, Signal};
use nix::unistd::Pid;
use std::collections::HashMap;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, MenuId, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use winit::event_loop::{ControlFlow, EventLoop};

#[derive(Debug, Clone)]
struct ProcessInfo {
    pid: u32,
    port: u16,
    name: String,
}

#[derive(Debug, Clone)]
enum AppMessage {
    ProcessesUpdated(Vec<ProcessInfo>),
    KillProcess(u32),
    KillAllProcesses,
    Quit,
}

struct AppState {
    processes: Arc<Mutex<Vec<ProcessInfo>>>,
    tray_icon: Option<TrayIcon>,
    menu_items: HashMap<String, MenuId>,
}

impl AppState {
    fn new() -> Self {
        Self {
            processes: Arc::new(Mutex::new(Vec::new())),
            tray_icon: None,
            menu_items: HashMap::new(),
        }
    }

    fn update_tray_icon(&mut self) {
        let processes = self.processes.lock().unwrap();
        let count = processes.len();
        
        let title = if count == 0 {
            "0".to_string()
        } else {
            // Option 1: Just the number (clean)
            count.to_string()
            
            // Option 2: Number with dot indicator
            // format!("{}•", count)
            
            // Option 3: Brackets for active processes
            // format!("[{}]", count)
            
            // Option 4: Process symbol
            // format!("{}⚡", count)
        };

        let tooltip = if count == 0 {
            "No development processes running".to_string()
        } else {
            let ports: Vec<String> = processes.iter().map(|p| p.port.to_string()).collect();
            format!("{} process{} on ports: {}", 
                   count, 
                   if count == 1 { "" } else { "es" }, 
                   ports.join(", "))
        };

        if let Some(tray) = &mut self.tray_icon {
            let _ = tray.set_title(Some(&title));
            let _ = tray.set_tooltip(Some(&tooltip));
        }
    }

    fn rebuild_menu(&mut self) -> Menu {
        let menu = Menu::new();
        self.menu_items.clear();

        // Kill All Processes button
        let kill_all_id = MenuId::new("kill_all");
        let kill_all = MenuItem::with_id(kill_all_id.clone(), "Kill All Processes", true, None);
        menu.append(&kill_all).unwrap();
        self.menu_items.insert("kill_all".to_string(), kill_all_id);

        // Quit button
        let quit_id = MenuId::new("quit");
        let quit = MenuItem::with_id(quit_id.clone(), "Quit", true, None);
        menu.append(&quit).unwrap();
        self.menu_items.insert("quit".to_string(), quit_id);

        // Separator
        menu.append(&PredefinedMenuItem::separator()).unwrap();

        // Individual process entries
        let processes = self.processes.lock().unwrap();
        for process in processes.iter() {
            let label = format!("Kill: Port {}: {} (PID {})", 
                              process.port, process.name, process.pid);
            let item_id = MenuId::new(&format!("process_{}", process.pid));
            let item = MenuItem::with_id(item_id.clone(), label, true, None);
            menu.append(&item).unwrap();
            self.menu_items.insert(format!("process_{}", process.pid), item_id);
        }

        menu
    }
}

fn scan_ports() -> Vec<ProcessInfo> {
    let mut processes = Vec::new();
    
    for port in 3000..=3020 {
        if let Ok(output) = Command::new("lsof")
            .args(&["-ti", &format!(":{}", port), "-sTCP:LISTEN"])
            .output()
        {
            if output.status.success() && !output.stdout.is_empty() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    if let Ok(pid) = line.trim().parse::<u32>() {
                        // Get process name
                        let name = get_process_name(pid).unwrap_or_else(|| "unknown".to_string());
                        processes.push(ProcessInfo { pid, port, name });
                    }
                }
            }
        }
    }
    
    processes
}

fn get_process_name(pid: u32) -> Option<String> {
    Command::new("ps")
        .args(&["-p", &pid.to_string(), "-o", "comm="])
        .output()
        .ok()
        .and_then(|output| {
            if output.status.success() {
                Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
            } else {
                None
            }
        })
}

fn kill_process_safe(pid: u32) -> Result<(), String> {
    let nix_pid = Pid::from_raw(pid as i32);
    
    // Try SIGTERM first
    if let Err(e) = signal::kill(nix_pid, Signal::SIGTERM) {
        return Err(format!("Failed to send SIGTERM to PID {}: {}", pid, e));
    }
    
    // Wait a bit for graceful shutdown
    thread::sleep(Duration::from_millis(500));
    
    // Check if process still exists
    if signal::kill(nix_pid, None).is_ok() {
        // Process still exists, use SIGKILL
        if let Err(e) = signal::kill(nix_pid, Signal::SIGKILL) {
            return Err(format!("Failed to send SIGKILL to PID {}: {}", pid, e));
        }
    }
    
    Ok(())
}

fn process_monitor_thread(tx: Sender<AppMessage>) {
    loop {
        let processes = scan_ports();
        if tx.send(AppMessage::ProcessesUpdated(processes)).is_err() {
            break;
        }
        thread::sleep(Duration::from_secs(2));
    }
}

fn create_icon() -> Icon {
    // Create a 16x16 terminal/process monitor icon
    let mut rgba = vec![0u8; 16 * 16 * 4]; // Transparent background
    
    // Terminal window outline
    let outline_pixels = [
        // Top border
        (2, 2), (3, 2), (4, 2), (5, 2), (6, 2), (7, 2), (8, 2), (9, 2), (10, 2), (11, 2), (12, 2), (13, 2),
        // Side borders
        (2, 3), (13, 3), (2, 4), (13, 4), (2, 5), (13, 5), (2, 6), (13, 6), (2, 7), (13, 7),
        (2, 8), (13, 8), (2, 9), (13, 9), (2, 10), (13, 10), (2, 11), (13, 11), (2, 12), (13, 12),
        // Bottom border
        (2, 13), (3, 13), (4, 13), (5, 13), (6, 13), (7, 13), (8, 13), (9, 13), (10, 13), (11, 13), (12, 13), (13, 13),
    ];
    
    // Terminal title bar
    let title_bar_pixels = [
        (3, 3), (4, 3), (5, 3), (6, 3), (7, 3), (8, 3), (9, 3), (10, 3), (11, 3), (12, 3),
    ];
    
    // Terminal content - command prompt style
    let content_pixels = [
        // > prompt
        (4, 5), (4, 6), (5, 5),
        // Process indicators (dots)
        (7, 5), (9, 5), (11, 5),
        (7, 7), (9, 7), (11, 7),
        (7, 9), (9, 9), (11, 9),
        // X marks for killed processes
        (7, 11), (9, 11), (11, 11), (8, 11), (10, 11), (12, 11),
    ];
    
    // Draw terminal outline in white/light gray
    for (x, y) in outline_pixels {
        if x < 16 && y < 16 {
            let idx = (y * 16 + x) * 4;
            rgba[idx] = 240;     // R
            rgba[idx + 1] = 240; // G  
            rgba[idx + 2] = 240; // B
            rgba[idx + 3] = 255; // A
        }
    }
    
    // Draw title bar in darker gray
    for (x, y) in title_bar_pixels {
        if x < 16 && y < 16 {
            let idx = (y * 16 + x) * 4;
            rgba[idx] = 180;     // R
            rgba[idx + 1] = 180; // G
            rgba[idx + 2] = 180; // B
            rgba[idx + 3] = 255; // A
        }
    }
    
    // Draw content in green (like terminal text)
    for (x, y) in content_pixels {
        if x < 16 && y < 16 {
            let idx = (y * 16 + x) * 4;
            rgba[idx] = 0;       // R
            rgba[idx + 1] = 255; // G (bright green)
            rgba[idx + 2] = 0;   // B
            rgba[idx + 3] = 255; // A
        }
    }
    
    Icon::from_rgba(rgba, 16, 16).expect("Failed to create icon")
}

fn main() {
    println!("Starting Zombie Status Bar...");
    
    let event_loop = EventLoop::new().expect("Failed to create event loop");
    let (tx, rx): (Sender<AppMessage>, Receiver<AppMessage>) = unbounded();
    
    let mut app_state = AppState::new();
    
    println!("Creating tray icon...");
    // Create tray icon
    let icon = create_icon();
    let menu = app_state.rebuild_menu();
    
    let tray_icon = match TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_icon(icon)
        .with_title("0")
        .with_tooltip("No development processes running")
        .build()
    {
        Ok(icon) => {
            println!("Tray icon created successfully");
            icon
        }
        Err(e) => {
            eprintln!("Failed to create tray icon: {}", e);
            std::process::exit(1);
        }
    };
    
    app_state.tray_icon = Some(tray_icon);
    
    println!("Starting background threads...");
    // Start process monitoring thread
    let monitor_tx = tx.clone();
    thread::spawn(move || {
        println!("Process monitor thread started");
        process_monitor_thread(monitor_tx);
    });
    
    // Handle menu events
    let menu_channel = MenuEvent::receiver();
    let menu_tx = tx.clone();
    thread::spawn(move || {
        println!("Menu event handler started");
        loop {
            if let Ok(event) = menu_channel.recv() {
                let menu_id = event.id;
                println!("Menu event received: {:?}", menu_id.0);
                
                if menu_id.0 == "kill_all" {
                    let _ = menu_tx.send(AppMessage::KillAllProcesses);
                } else if menu_id.0 == "quit" {
                    let _ = menu_tx.send(AppMessage::Quit);
                } else if menu_id.0.starts_with("process_") {
                    if let Some(pid_str) = menu_id.0.strip_prefix("process_") {
                        if let Ok(pid) = pid_str.parse::<u32>() {
                            let _ = menu_tx.send(AppMessage::KillProcess(pid));
                        }
                    }
                }
            }
        }
    });
    
    println!("Starting event loop...");
    event_loop.run(move |_event, _target| {
        _target.set_control_flow(ControlFlow::Poll);
        
        // Process messages from other threads
        while let Ok(msg) = rx.try_recv() {
            match msg {
                AppMessage::ProcessesUpdated(processes) => {
                    *app_state.processes.lock().unwrap() = processes;
                    app_state.update_tray_icon();
                    
                    // Rebuild menu with new processes
                    let new_menu = app_state.rebuild_menu();
                    if let Some(tray) = &mut app_state.tray_icon {
                        tray.set_menu(Some(Box::new(new_menu)));
                    }
                }
                AppMessage::KillProcess(pid) => {
                    if let Err(e) = kill_process_safe(pid) {
                        eprintln!("Error killing process {}: {}", pid, e);
                    }
                }
                AppMessage::KillAllProcesses => {
                    let processes = app_state.processes.lock().unwrap().clone();
                    for process in processes {
                        if let Err(e) = kill_process_safe(process.pid) {
                            eprintln!("Error killing process {}: {}", process.pid, e);
                        }
                    }
                }
                AppMessage::Quit => {
                    _target.exit();
                }
            }
        }
    }).expect("Failed to run event loop");
}
