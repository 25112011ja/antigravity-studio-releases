use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::thread;
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::WebViewBuilder;

fn start_local_bridge() {
    thread::spawn(|| {
        let listener = match TcpListener::bind("127.0.0.1:47821") {
            Ok(l) => l,
            Err(_) => return,
        };
        for stream in listener.incoming().flatten() {
            thread::spawn(move || handle_http(stream));
        }
    });
}

fn handle_http(mut stream: std::net::TcpStream) {
    let mut buf = [0u8; 32768];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let first = req.lines().next().unwrap_or("");
    let cors = "Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\n";

    if first.starts_with("OPTIONS ") {
        let _ = stream.write_all(format!("HTTP/1.1 204 No Content\r\n{}\r\n", cors).as_bytes());
        return;
    }
    if first.starts_with("GET /health") {
        let cores = thread::available_parallelism().map(|x| x.get()).unwrap_or(4);
        let body = format!("{{\"ok\":true,\"desktop\":true,\"cores\":{},\"agentic\":true}}", cores);
        let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n{}Content-Length: {}\r\n\r\n{}", cors, body.len(), body);
        let _ = stream.write_all(resp.as_bytes());
        return;
    }
    if first.starts_with("POST /agent/run") {
        let body_part = req.split("\r\n\r\n").nth(1).unwrap_or("{}");
        let reply = run_local_agent_prompt(body_part);
        let escaped = reply.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "");
        let json = format!("{{\"ok\":true,\"reply\":\"{}\"}}", escaped);
        let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n{}Content-Length: {}\r\n\r\n{}", cors, json.len(), json);
        let _ = stream.write_all(resp.as_bytes());
        return;
    }
    let _ = stream.write_all(format!("HTTP/1.1 404 Not Found\r\n{}Content-Length: 0\r\n\r\n", cors).as_bytes());
}

fn run_local_agent_prompt(raw_json: &str) -> String {
    // Extract "prompt":"..." minimally without extra crates
    let prompt = raw_json
        .split("\"prompt\"")
        .nth(1)
        .and_then(|s| s.split(':').nth(1))
        .map(|s| s.trim().trim_matches(|c| c == '{' || c == '}' || c == '"'))
        .unwrap_or("")
        .to_string();
    if prompt.is_empty() {
        return "Пустой запрос для локального агента.".into();
    }
    let out = Command::new("ollama")
        .args(["run", "qwen4-35b:latest", &prompt])
        .output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Ok(o) => format!("Ollama вернула ошибку: {}", String::from_utf8_lossy(&o.stderr).trim()),
        Err(_) => "Локальная модель Ollama (qwen4-35b:latest) не запущена на этом ПК. Запусти Ollama и повтори запрос.".into(),
    }
}

pub fn launch_app(title: &str, url: &str) {
    start_local_bridge();

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title(title)
        .with_inner_size(LogicalSize::new(1240.0, 820.0))
        .with_min_inner_size(LogicalSize::new(420.0, 600.0))
        .build(&event_loop)
        .expect("Failed to create window");

    let builder = WebViewBuilder::new()
        .with_url(url)
        .with_initialization_script("window.__ANTIGRAVITY_DESKTOP__ = true;")
        .with_background_color((14, 15, 18, 255))
        .with_new_window_req_handler(|target_url| {
            let _ = open::that(&target_url);
            false
        })
        .with_navigation_handler(|target_url| {
            if target_url.starts_with("https://t.me/")
                || target_url.starts_with("tg://")
                || target_url.contains("monobank.ua")
                || target_url.contains("cryptobot")
                || target_url.contains("github.com")
            {
                let _ = open::that(&target_url);
                return false;
            }
            true
        });

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    let _webview = builder.build(&window).expect("Failed to build WebView");

    #[cfg(target_os = "linux")]
    let _webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let vbox = window.default_vbox().expect("GTK vbox missing");
        builder.build_gtk(vbox).expect("Failed to build GTK WebView")
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *control_flow = ControlFlow::Exit;
        }
    });
}
