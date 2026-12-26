use std::fs;
use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const PAYLOAD_GOODBYEDPI: &[u8] = include_bytes!("../assets/goodbyedpi.exe");
pub const PAYLOAD_WINDIVERT_DLL: &[u8] = include_bytes!("../assets/WinDivert.dll");
pub const PAYLOAD_WINDIVERT_SYS: &[u8] = include_bytes!("../assets/WinDivert64.sys");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ServiceState {
    Running,
    Stopped,
    Pending,
    NotInstalled,
    Unknown,
}

impl ServiceState {
    pub fn label(self) -> &'static str {
        match self {
            ServiceState::Running => "ÇALIŞIYOR",
            ServiceState::Stopped => "DURDU",
            ServiceState::Pending => "BEKLİYOR",
            ServiceState::NotInstalled => "KURULU DEĞİL",
            ServiceState::Unknown => "BİLİNMİYOR",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Profile {
    pub id: &'static str,
    pub name: &'static str,
    pub tag: &'static str,
    pub args: &'static str,
}

pub const PROFILES: &[Profile] = &[
    Profile {
        id: "dnsredir",
        name: "Türkiye DNS",
        tag: "ÖNERİLEN",
        args: "-5 --set-ttl 5 --dns-addr 77.88.8.8 --dns-port 1253 --dnsv6-addr 2a02:6b8::feed:0ff --dnsv6-port 1253",
    },
    Profile {
        id: "superonline",
        name: "Superonline",
        tag: "ALT",
        args: "--set-ttl 3",
    },
    Profile {
        id: "aggressive",
        name: "Agresif (-9)",
        tag: "GÜÇLÜ",
        args: "-9 --dns-addr 77.88.8.8 --dns-port 1253 --dnsv6-addr 2a02:6b8::feed:0ff --dnsv6-port 1253",
    },
    Profile {
        id: "balanced",
        name: "Dengeli (-5)",
        tag: "TEMİZ",
        args: "-5 --set-ttl 5",
    },
    Profile {
        id: "custom",
        name: "Özel Ayar",
        tag: "ÖZEL",
        args: "-5 --set-ttl 5",
    },
];

pub struct Backend {
    pub install_dir: PathBuf,
    pub child: Option<Child>,
    pub logs: Arc<Mutex<Vec<String>>>,
    pub service_state: ServiceState,
    pub service_bin_path: String,
}

impl Backend {
    pub fn new() -> Self {
        let base = std::env::var_os("ProgramData")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
        let install_dir = base.join("PDPI").join("bin");

        let mut b = Self {
            install_dir,
            child: None,
            logs: Arc::new(Mutex::new(Vec::new())),
            service_state: ServiceState::Unknown,
            service_bin_path: String::new(),
        };
        b.log("Hazır.");
        b.refresh_service_status();
        b
    }

    pub fn log(&self, msg: &str) {
        if let Ok(mut guard) = self.logs.lock() {
            guard.push(format!("[PDPI] {}", msg));
            if guard.len() > 300 {
                let excess = guard.len() - 300;
                guard.drain(0..excess);
            }
        }
    }

    pub fn get_logs(&self) -> Vec<String> {
        self.logs.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn clear_logs(&self) {
        if let Ok(mut guard) = self.logs.lock() {
            guard.clear();
        }
    }

    pub fn exe_path(&self) -> PathBuf {
        self.install_dir.join("goodbyedpi.exe")
    }

    pub fn ensure_extracted(&mut self) -> Result<PathBuf, String> {
        if let Err(e) = fs::create_dir_all(&self.install_dir) {
            if let Some(local) = std::env::var_os("LOCALAPPDATA") {
                let alt = PathBuf::from(local).join("PDPI").join("bin");
                if fs::create_dir_all(&alt).is_ok() {
                    self.install_dir = alt;
                } else {
                    return Err(format!("Klasör oluşturulamadı ({:?}): {}", self.install_dir, e));
                }
            } else {
                return Err(format!("Klasör oluşturulamadı ({:?}): {}", self.install_dir, e));
            }
        }

        let files: [(&str, &[u8]); 3] = [
            ("goodbyedpi.exe", PAYLOAD_GOODBYEDPI),
            ("WinDivert.dll", PAYLOAD_WINDIVERT_DLL),
            ("WinDivert64.sys", PAYLOAD_WINDIVERT_SYS),
        ];

        for (name, bytes) in files {
            let path = self.install_dir.join(name);
            write_if_changed(&path, bytes)?;
        }

        Ok(self.exe_path())
    }

    pub fn is_process_running(&mut self) -> bool {
        if let Some(child) = &mut self.child {
            match child.try_wait() {
                Ok(None) => true,
                Ok(Some(status)) => {
                    self.log(&format!("İşlem kapandı ({}).", status));
                    self.child = None;
                    false
                }
                Err(_) => {
                    self.child = None;
                    false
                }
            }
        } else {
            false
        }
    }

    pub fn start_process(&mut self, args: &str) -> Result<(), String> {
        if self.is_process_running() {
            return Err("İşlem zaten çalışıyor.".into());
        }
        if self.service_state == ServiceState::Running {
            return Err("Servis zaten çalışıyor. Önce servisi durdurun.".into());
        }

        let exe = self.ensure_extracted()?;
        let parsed_args = split_args(args);
        self.log(&format!("Başlatılıyor: {}", args));

        let mut cmd = Command::new(&exe);
        cmd.args(&parsed_args)
            .current_dir(&self.install_dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW);

        let mut child = cmd.spawn().map_err(|e| format!("Başlatılamadı: {}", e))?;

        if let Some(stdout) = child.stdout.take() {
            let logs = Arc::clone(&self.logs);
            thread::spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.lines().map_while(Result::ok) {
                    if let Ok(mut g) = logs.lock() {
                        g.push(line);
                    }
                }
            });
        }
        if let Some(stderr) = child.stderr.take() {
            let logs = Arc::clone(&self.logs);
            thread::spawn(move || {
                let reader = BufReader::new(stderr);
                for line in reader.lines().map_while(Result::ok) {
                    if let Ok(mut g) = logs.lock() {
                        g.push(format!("[HATA] {}", line));
                    }
                }
            });
        }

        self.child = Some(child);
        Ok(())
    }

    pub fn stop_process(&mut self) -> Result<(), String> {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
            let _ = run_sc(&["stop", "WinDivert"]);
            let _ = run_sc(&["stop", "WinDivert14"]);
            self.log("İşlem durduruldu.");
            Ok(())
        } else {
            Err("Çalışan işlem yok.".into())
        }
    }

    pub fn refresh_service_status(&mut self) {
        match run_sc(&["query", "GoodbyeDPI"]) {
            Ok((code, out)) => {
                if code == 1060 || out.contains("1060") || out.contains("does not exist") {
                    self.service_state = ServiceState::NotInstalled;
                    self.service_bin_path.clear();
                } else if out.contains("RUNNING") {
                    self.service_state = ServiceState::Running;
                } else if out.contains("STOPPED") {
                    self.service_state = ServiceState::Stopped;
                } else if out.contains("PENDING") {
                    self.service_state = ServiceState::Pending;
                } else {
                    self.service_state = ServiceState::Unknown;
                }
            }
            Err(_) => {
                self.service_state = ServiceState::Unknown;
            }
        }

        if self.service_state != ServiceState::NotInstalled {
            if let Ok((0, qc_out)) = run_sc(&["qc", "GoodbyeDPI"]) {
                for line in qc_out.lines() {
                    let trimmed = line.trim();
                    if let Some(rest) = trimmed.strip_prefix("BINARY_PATH_NAME") {
                        if let Some((_, val)) = rest.split_once(':') {
                            self.service_bin_path = val.trim().to_string();
                        }
                    }
                }
            }
        }
    }

    pub fn active_service_profile_name(&self) -> Option<&'static str> {
        if self.service_state == ServiceState::NotInstalled || self.service_bin_path.is_empty() {
            return None;
        }
        let installed_args = extract_args_from_bin_path(&self.service_bin_path);
        for prof in PROFILES.iter() {
            if prof.id != "custom" && normalize_ws(prof.args) == normalize_ws(&installed_args) {
                return Some(prof.name);
            }
        }
        Some("Özel Ayar")
    }

    pub fn install_service(&mut self, args: &str) -> Result<(), String> {
        if self.is_process_running() {
            let _ = self.stop_process();
        }
        let exe = self.ensure_extracted()?;
        let _ = run_sc(&["stop", "GoodbyeDPI"]);
        let _ = run_sc(&["delete", "GoodbyeDPI"]);
        std::thread::sleep(std::time::Duration::from_millis(350));

        let bin_path = if args.trim().is_empty() {
            format!("\"{}\"", exe.display())
        } else {
            format!("\"{}\" {}", exe.display(), args.trim())
        };

        let (code, out) = run_sc(&[
            "create",
            "GoodbyeDPI",
            "binPath=",
            &bin_path,
            "start=",
            "auto",
        ])?;

        if code != 0 {
            return Err(format!("Servis oluşturulamadı ({}): {}", code, out.trim()));
        }

        let _ = run_sc(&[
            "description",
            "GoodbyeDPI",
            "PDPI Otomatik GoodbyeDPI Servisi",
        ]);

        let (sc_code, sc_out) = run_sc(&["start", "GoodbyeDPI"])?;
        if sc_code != 0 {
            self.refresh_service_status();
            return Err(format!("Servis kuruldu ama başlatılamadı ({}): {}", sc_code, sc_out.trim()));
        }

        self.refresh_service_status();
        self.log("Servis kuruldu ve başlatıldı (otomatik başlangıç).");
        Ok(())
    }

    pub fn start_service(&mut self) -> Result<(), String> {
        if self.is_process_running() {
            let _ = self.stop_process();
        }
        let (code, out) = run_sc(&["start", "GoodbyeDPI"])?;
        self.refresh_service_status();
        if code != 0 {
            return Err(format!("Servis başlatılamadı ({}): {}", code, out.trim()));
        }
        self.log("Servis başlatıldı.");
        Ok(())
    }

    pub fn stop_service(&mut self) -> Result<(), String> {
        let (code, out) = run_sc(&["stop", "GoodbyeDPI"])?;
        let _ = run_sc(&["stop", "WinDivert"]);
        let _ = run_sc(&["stop", "WinDivert14"]);
        self.refresh_service_status();
        if code != 0 && !out.contains("1062") {
            return Err(format!("Servis durdurulamadı ({}): {}", code, out.trim()));
        }
        self.log("Servis durduruldu.");
        Ok(())
    }

    pub fn remove_service(&mut self) -> Result<(), String> {
        let _ = run_sc(&["stop", "GoodbyeDPI"]);
        let (code, out) = run_sc(&["delete", "GoodbyeDPI"])?;
        let _ = run_sc(&["stop", "WinDivert"]);
        let _ = run_sc(&["delete", "WinDivert"]);
        let _ = run_sc(&["stop", "WinDivert14"]);
        let _ = run_sc(&["delete", "WinDivert14"]);
        self.refresh_service_status();
        if code != 0 && code != 1060 && !out.contains("1060") {
            return Err(format!("Servis kaldırılamadı ({}): {}", code, out.trim()));
        }
        self.log("Servis ve sürücüler kaldırıldı.");
        Ok(())
    }
}

fn write_if_changed(path: &Path, expected: &[u8]) -> Result<(), String> {
    if let Ok(existing) = fs::read(path) {
        if existing == expected {
            return Ok(());
        }
    }
    fs::write(path, expected).map_err(|e| format!("Dosya yazılamadı ({:?}): {}", path, e))
}

fn run_sc(args: &[&str]) -> Result<(i32, String), String> {
    let output = Command::new("sc.exe")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("sc.exe çalıştırılamadı: {}", e))?;

    let code = output.status.code().unwrap_or(-1);
    let mut text = String::from_utf8_lossy(&output.stdout).to_string();
    if !output.stderr.is_empty() {
        text.push_str(&String::from_utf8_lossy(&output.stderr));
    }
    Ok((code, text))
}

fn extract_args_from_bin_path(bin_path: &str) -> String {
    let trimmed = bin_path.trim();
    if let Some(rest) = trimmed.strip_prefix('"') {
        if let Some((_, after_quote)) = rest.split_once('"') {
            return after_quote.trim().to_string();
        }
    }
    if let Some((_, after_space)) = trimmed.split_once(char::is_whitespace) {
        return after_space.trim().to_string();
    }
    String::new()
}

fn normalize_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn split_args(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in input.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            c if c.is_whitespace() && !in_quotes => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}
