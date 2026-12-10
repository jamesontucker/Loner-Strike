//! Whether the system lets Loner-Strike show notifications (careernotify.rs).
//!
//! - **macOS** asks the person once (UNUserNotificationCenter): the app asks when a notification
//!   setting is switched on, or from Settings' button, never by itself at start. Denied: the
//!   page points to System Settings › Notifications › Loner-Strike. Only the app bundle can ask
//!   (a development build run from Terminal reads "unknown", and its notifications come from
//!   Terminal).
//! - **Windows and Linux** don't ask: "granted" (Windows' own Focus assist / Do not disturb, or a
//!   switched-off app in Settings › System › Notifications, still hides them; the page says so).
//!
//! States: "granted", "denied", "notAsked", "unknown".

#[cfg(target_os = "macos")]
mod mac {
    use block2::RcBlock;
    use objc2::runtime::Bool;
    use objc2_foundation::{NSBundle, NSError};
    use objc2_user_notifications::{UNAuthorizationOptions, UNAuthorizationStatus, UNNotificationSettings, UNUserNotificationCenter};
    use std::ptr::NonNull;
    use std::sync::mpsc;
    use std::time::Duration;

    /// Only an app bundle has a notification center (asking without one ends the process)
    fn bundled() -> bool {
        let b = NSBundle::mainBundle();
        b.bundleIdentifier().is_some() && b.bundlePath().to_string().ends_with(".app")
    }

    fn word(s: UNAuthorizationStatus) -> &'static str {
        if s == UNAuthorizationStatus::NotDetermined {
            "notAsked"
        } else if s == UNAuthorizationStatus::Denied {
            "denied"
        } else {
            "granted"
        }
    }

    pub fn state() -> &'static str {
        if !bundled() {
            return "unknown";
        }
        let (tx, rx) = mpsc::channel::<isize>();
        let block = RcBlock::new(move |s: NonNull<UNNotificationSettings>| {
            // SAFETY: the system hands a valid settings object for the call
            let st = unsafe { s.as_ref() }.authorizationStatus();
            let _ = tx.send(st.0);
        });
        UNUserNotificationCenter::currentNotificationCenter().getNotificationSettingsWithCompletionHandler(&block);
        rx.recv_timeout(Duration::from_secs(3)).map(|s| word(UNAuthorizationStatus(s))).unwrap_or("unknown")
    }

    pub fn request() -> &'static str {
        if !bundled() {
            return "unknown";
        }
        let (tx, rx) = mpsc::channel::<bool>();
        let block = RcBlock::new(move |granted: Bool, _e: *mut NSError| {
            let _ = tx.send(granted.as_bool());
        });
        UNUserNotificationCenter::currentNotificationCenter().requestAuthorizationWithOptions_completionHandler(UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound, &block);
        // (the person answers the system's question: a minute, then whatever it is by then)
        match rx.recv_timeout(Duration::from_secs(60)) {
            Ok(true) => "granted",
            Ok(false) => "denied",
            Err(_) => state(),
        }
    }
}

pub fn state() -> &'static str {
    #[cfg(target_os = "macos")]
    return mac::state();
    #[cfg(not(target_os = "macos"))]
    "granted"
}

pub fn request() -> &'static str {
    #[cfg(target_os = "macos")]
    return mac::request();
    #[cfg(not(target_os = "macos"))]
    "granted"
}
