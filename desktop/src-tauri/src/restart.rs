#[cfg(target_os = "macos")]
use std::path::Path;
#[cfg(target_os = "macos")]
use std::process::{Command, Stdio};

#[cfg(target_os = "macos")]
const HANDOFF_SCRIPT: &str = r#"
pid="$1"
bundle="$2"
kill="$3"
sleep="$4"
open="$5"
logger="$6"
attempt=0
while "$kill" -0 "$pid" 2>/dev/null; do
  attempt=$((attempt + 1))
  if [ "$attempt" -ge 300 ]; then
    "$logger" -t finanzas-restart "Timed out waiting for the previous process to exit"
    exit 1
  fi
  "$sleep" 0.1
done
if ! "$open" "$bundle"; then
  "$logger" -t finanzas-restart "Failed to open the updated application bundle"
  exit 1
fi
"#;

#[cfg(target_os = "macos")]
fn helper_command(pid: u32, bundle: &Path) -> Command {
    helper_command_with_tools(
        pid,
        bundle,
        "/bin/kill",
        "/bin/sleep",
        "/usr/bin/open",
        "/usr/bin/logger",
    )
}

#[cfg(target_os = "macos")]
fn helper_command_with_tools(
    pid: u32,
    bundle: &Path,
    kill: &str,
    sleep: &str,
    open: &str,
    logger: &str,
) -> Command {
    let mut command = Command::new("/bin/sh");
    command
        .arg("-c")
        .arg(HANDOFF_SCRIPT)
        .arg("finanzas-restart")
        .arg(pid.to_string())
        .arg(bundle)
        .arg(kill)
        .arg(sleep)
        .arg(open)
        .arg(logger)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

#[cfg(target_os = "macos")]
fn enclosing_app_bundle(executable: &Path) -> Option<&Path> {
    executable
        .ancestors()
        .find(|path| path.extension().is_some_and(|ext| ext == "app"))
}

/// Restarts through LaunchServices on macOS only after this process has fully exited.
#[tauri::command]
pub(crate) fn restart_after_update(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        // The updater may have moved the original executable during the bundle swap.
        let executable = tauri::process::current_binary(&tauri::Env::default())
            .map_err(|error| format!("Could not locate the running application: {error}"))?;
        let bundle = enclosing_app_bundle(&executable).ok_or_else(|| {
            format!(
                "Could not locate the macOS application bundle from {}",
                executable.display()
            )
        })?;
        helper_command(std::process::id(), bundle)
            .spawn()
            .map_err(|error| format!("Could not start the macOS restart helper: {error}"))?;
        app.exit(0);
    }

    #[cfg(not(target_os = "macos"))]
    app.request_restart();

    Ok(())
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::{enclosing_app_bundle, helper_command, helper_command_with_tools};
    use std::path::Path;

    #[test]
    fn helper_receives_pid_and_bundle_as_separate_arguments() {
        let bundle = Path::new("/Applications/Finanzas; touch /tmp/not-run.app");
        let command = helper_command(42, bundle);
        let args: Vec<_> = command.get_args().collect();

        assert_eq!(args[0], "-c");
        assert_eq!(args[2], "finanzas-restart");
        assert_eq!(args[3], "42");
        assert_eq!(args[4], bundle.as_os_str());
        assert_eq!(args[5], "/bin/kill");
        assert_eq!(args[6], "/bin/sleep");
        assert_eq!(args[7], "/usr/bin/open");
    }

    #[test]
    fn helper_waits_with_a_bound_then_opens_without_forcing_a_new_instance() {
        let command = helper_command(42, Path::new("/Applications/Finanzas.app"));
        let args: Vec<_> = command.get_args().collect();
        let script = args[1].to_string_lossy();

        assert!(script.contains("-ge 300"));
        assert!(script.contains("\"$open\" \"$bundle\""));
        assert!(!script.contains("-n"));
    }

    #[test]
    fn bundle_lookup_finds_the_enclosing_app_but_not_a_development_binary() {
        assert_eq!(
            enclosing_app_bundle(Path::new(
                "/Applications/Finanzas.app/Contents/MacOS/finanzas"
            )),
            Some(Path::new("/Applications/Finanzas.app")),
        );
        assert_eq!(enclosing_app_bundle(Path::new("/tmp/finanzas")), None);
    }

    #[test]
    fn helper_waits_for_the_old_pid_then_opens_the_bundle_once() {
        let temp = test_dir("handoff");
        let events = temp.join("events");
        let released = temp.join("released");
        let kill = write_stub(
            &temp,
            "kill",
            &format!(
                "if [ -f '{}' ]; then exit 1; fi\nprintf 'kill\\n' >> '{}'\nexit 0\n",
                released.display(),
                events.display()
            ),
        );
        let sleep = write_stub(
            &temp,
            "sleep",
            &format!(
                "printf 'sleep:%s\\n' \"$1\" >> '{}'\ntouch '{}'\n",
                events.display(),
                released.display()
            ),
        );
        let open = write_stub(
            &temp,
            "open",
            &format!("printf 'open:%s\\n' \"$1\" >> '{}'\n", events.display()),
        );
        let logger = write_stub(
            &temp,
            "logger",
            &format!("printf 'log\\n' >> '{}'\n", events.display()),
        );
        let bundle = Path::new("/Applications/Finanzas; keep spaces.app");

        let status = helper_command_with_tools(42, bundle, &kill, &sleep, &open, &logger)
            .status()
            .expect("helper should run");

        assert!(status.success());
        let output = std::fs::read_to_string(&events).unwrap();
        assert_eq!(output.matches("kill\n").count(), 1);
        assert_eq!(output.matches("sleep:0.1\n").count(), 1);
        assert_eq!(
            output
                .matches("open:/Applications/Finanzas; keep spaces.app\n")
                .count(),
            1
        );
        assert!(output.find("sleep:0.1").unwrap() < output.find("open:").unwrap());
        std::fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn helper_logs_a_delayed_open_failure() {
        let temp = test_dir("open-failure");
        let events = temp.join("events");
        let kill = write_stub(&temp, "kill", "exit 1\n");
        let sleep = write_stub(&temp, "sleep", "exit 0\n");
        let open = write_stub(&temp, "open", "exit 1\n");
        let logger = write_stub(
            &temp,
            "logger",
            &format!("printf 'log\\n' >> '{}'\n", events.display()),
        );

        let status = helper_command_with_tools(
            42,
            Path::new("/Applications/Finanzas.app"),
            &kill,
            &sleep,
            &open,
            &logger,
        )
        .status()
        .expect("helper should run");

        assert!(!status.success());
        assert_eq!(std::fs::read_to_string(&events).unwrap(), "log\n");
        std::fs::remove_dir_all(temp).unwrap();
    }

    fn test_dir(label: &str) -> std::path::PathBuf {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "finanzas-restart-{}-{label}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        path
    }

    fn write_stub(directory: &Path, name: &str, body: &str) -> String {
        use std::os::unix::fs::PermissionsExt;
        let path = directory.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{body}")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        path.to_string_lossy().into_owned()
    }
}
