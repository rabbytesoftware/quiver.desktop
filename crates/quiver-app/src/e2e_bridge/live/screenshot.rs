use std::process::Command;

pub fn capture_window() -> Result<Vec<u8>, String> {
    #[cfg(target_os = "linux")]
    {
        linux()
    }
    #[cfg(target_os = "macos")]
    {
        macos()
    }
    #[cfg(target_os = "windows")]
    {
        windows()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Err("screenshots are not supported on this platform".into())
    }
}

#[cfg(target_os = "linux")]
fn linux() -> Result<Vec<u8>, String> {
    let target = super::os_mouse::main_window().unwrap_or_else(|_| "root".to_owned());
    let mut args = vec!["-window".to_string(), target.clone()];
    if crate::services::native_menu::record().open && target != "root" {
        if let Some(rect) = geometry(&target) {
            args = vec![
                "-window".into(),
                "root".into(),
                "-crop".into(),
                rect,
                "+repage".into(),
            ];
        }
    }
    args.push("png:-".into());
    let out = Command::new("import")
        .args(&args)
        .output()
        .map_err(|e| format!("ImageMagick `import` is required for screenshots: {e}"))?;
    if out.status.success() && !out.stdout.is_empty() {
        Ok(out.stdout)
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

#[cfg(target_os = "linux")]
fn geometry(window: &str) -> Option<String> {
    let out = Command::new("xdotool")
        .args(["getwindowgeometry", "--shell", window])
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    let get = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(&format!("{key}=")))
            .map(str::to_owned)
    };
    Some(format!(
        "{}x{}+{}+{}",
        get("WIDTH")?,
        get("HEIGHT")?,
        get("X")?,
        get("Y")?
    ))
}

#[cfg(target_os = "macos")]
fn macos() -> Result<Vec<u8>, String> {
    let path = std::env::temp_dir().join(format!("quiver-shot-{}.png", std::process::id()));
    let status = Command::new("screencapture")
        .args(["-x", "-t", "png"])
        .arg(&path)
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(
            "screencapture failed (grant Screen Recording permission to the terminal)".into(),
        );
    }
    let bytes = std::fs::read(&path).map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&path);
    bytes
}

#[cfg(target_os = "windows")]
fn windows() -> Result<Vec<u8>, String> {
    let path = std::env::temp_dir().join(format!("quiver-shot-{}.png", std::process::id()));
    let script = format!(
        "Add-Type -AssemblyName System.Windows.Forms,System.Drawing; \
         $b=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds; \
         $bmp=New-Object System.Drawing.Bitmap $b.Width,$b.Height; \
         [System.Drawing.Graphics]::FromImage($bmp).CopyFromScreen($b.Location,[System.Drawing.Point]::Empty,$b.Size); \
         $bmp.Save('{}')",
        path.display()
    );
    let status = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("powershell screenshot failed".into());
    }
    let bytes = std::fs::read(&path).map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&path);
    bytes
}
