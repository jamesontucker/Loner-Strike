//! The system's side of sharing a card: the clipboard (every system) and the share sheet
//! (macOS: NSSharingServicePicker; Windows: the Share window of DataTransferManager). Linux has
//! no common share sheet, so the page doesn't offer one there.

use std::path::Path;
#[cfg(any(target_os = "macos", windows))]
use std::time::Duration;

/// Whether this system has a share sheet the app can open.
pub fn available() -> bool {
    cfg!(any(target_os = "macos", windows))
}

/// The card on the clipboard as a picture. The clipboard object is kept for the app's life:
/// on Linux a copied picture lasts only as long as the program that copied it holds it.
pub fn copy_png(png: &[u8]) -> Result<(), String> {
    use std::sync::{Mutex, OnceLock};
    static CB: OnceLock<Mutex<Option<arboard::Clipboard>>> = OnceLock::new();
    let img = image::load_from_memory_with_format(png, image::ImageFormat::Png).map_err(|e| e.to_string())?.to_rgba8();
    let (w, h) = img.dimensions();
    let data = arboard::ImageData { width: w as usize, height: h as usize, bytes: std::borrow::Cow::Owned(img.into_raw()) };
    let mut g = CB.get_or_init(|| Mutex::new(None)).lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        *g = Some(arboard::Clipboard::new().map_err(|e| crate::i18n::Msg::new("share.native.couldntReachClipboardSave", "Couldn't reach the clipboard ({{reason}}). Save the picture instead.").arg("reason", &e).en())?);
    }
    let cb = g.as_mut().expect("clipboard");
    cb.set_image(data).map_err(|e| crate::i18n::Msg::new("share.native.couldntCopyPictureSave", "Couldn't copy the picture ({{reason}}). Save it instead.").arg("reason", &e).en())
}

/// Opens the share sheet for the file at `path`, pointing at (x, y) in the window.
#[cfg(target_os = "macos")]
pub fn share_sheet(app: &tauri::AppHandle, path: &Path, x: f64, y: f64) -> Result<(), String> {
    use tauri::Manager;
    let win = app.get_webview_window("main").ok_or_else(|| crate::i18n::Msg::new("share.native.lonerStrikeWindowIsnt", "The Loner-Strike window isn't open.").en())?;
    let view = win.ns_view().map_err(|e| e.to_string())? as usize;
    let path = path.to_string_lossy().to_string();
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = tx.send(mac::show(view, &path, x, y));
    })
    .map_err(|e| e.to_string())?;
    rx.recv_timeout(Duration::from_secs(10)).map_err(|_| crate::i18n::Msg::new("share.native.shareSheetDidntOpen", "The share sheet didn't open.").en())?
}

#[cfg(target_os = "macos")]
mod mac {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSSharingServicePicker, NSView};
    use objc2_foundation::{NSArray, NSPoint, NSRect, NSRectEdge, NSSize, NSString, NSURL};
    use std::cell::RefCell;

    thread_local! {
        /// the open picker (kept alive while it shows)
        static PICKER: RefCell<Option<Retained<NSSharingServicePicker>>> = const { RefCell::new(None) };
    }

    /// On the main thread: the picker for one file, at (x, y) from the view's top left.
    pub fn show(view: usize, path: &str, x: f64, y: f64) -> Result<(), String> {
        let _main = MainThreadMarker::new().ok_or("not on the main thread")?;
        if view == 0 {
            return Err(crate::i18n::Msg::new("share.native.lonerStrikeWindowIsnt", "The Loner-Strike window isn't open.").en().into());
        }
        // SAFETY: tauri's ns_view is the window's live content view, used on the main thread
        let view: &NSView = unsafe { &*(view as *const NSView) };
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        let item: Retained<AnyObject> = url.into();
        let items = NSArray::from_retained_slice(&[item]);
        let picker = unsafe { NSSharingServicePicker::initWithItems(NSSharingServicePicker::alloc(), &items) };
        let b = view.bounds();
        let vy = if view.isFlipped() { y } else { b.size.height - y };
        let rect = NSRect::new(NSPoint::new(x.clamp(0.0, b.size.width), vy.clamp(0.0, b.size.height)), NSSize::new(1.0, 1.0));
        picker.showRelativeToRect_ofView_preferredEdge(rect, view, NSRectEdge::MinY);
        PICKER.with(|p| *p.borrow_mut() = Some(picker));
        Ok(())
    }
}

/// Opens the Windows Share window for the file at `path`.
#[cfg(windows)]
pub fn share_sheet(app: &tauri::AppHandle, path: &Path, _x: f64, _y: f64) -> Result<(), String> {
    use tauri::Manager;
    let win = app.get_webview_window("main").ok_or_else(|| crate::i18n::Msg::new("share.native.lonerStrikeWindowIsnt", "The Loner-Strike window isn't open.").en())?;
    let hwnd = win.hwnd().map_err(|e| e.to_string())?.0 as isize;
    let path = path.to_path_buf();
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = tx.send(win32::file(&path).map_err(|e| crate::i18n::Msg::new("share.native.couldntHandPictureWindows", "Couldn't hand the picture to Windows ({{reason}}).").arg("reason", &e).en()).and_then(|file| win32::show(hwnd, file).map_err(|e| crate::i18n::Msg::new("share.native.shareWindowDidntOpen", "The Share window didn't open ({{reason}}).").arg("reason", &e).en())));
    })
    .map_err(|e| e.to_string())?;
    rx.recv_timeout(Duration::from_secs(10)).map_err(|_| crate::i18n::Msg::new("share.native.shareWindowDidntOpenPlain", "The Share window didn't open.").en())?
}

#[cfg(windows)]
mod win32 {
    use std::path::Path;
    use std::sync::Mutex;
    use windows::core::{factory, AgileReference, Interface, Ref, HSTRING};
    use windows::ApplicationModel::DataTransfer::{DataRequestedEventArgs, DataTransferManager};
        use windows::Foundation::TypedEventHandler;
    use windows::Storage::Streams::RandomAccessStreamReference;
    use windows::Storage::{IStorageItem, StorageFile};
    use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::Shell::IDataTransferManagerInterop;

    /// the handler registered last (one at a time: each share replaces it)
    static TOKEN: Mutex<Option<i64>> = Mutex::new(None);

    /// The file as Windows' storage item (a local file: Windows answers at once; its storage
    /// objects stay on the window's thread, where the Share window wants them).
    pub fn file(path: &Path) -> windows::core::Result<StorageFile> {
        StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_os_str()))?.join()
    }

    /// On the window's thread: the Share window for `hwnd`, offering the file.
    pub fn show(hwnd: isize, file: StorageFile) -> windows::core::Result<()> {
        let hwnd = HWND(hwnd as *mut core::ffi::c_void);
        let interop = factory::<DataTransferManager, IDataTransferManagerInterop>()?;
        let dtm: DataTransferManager = unsafe { interop.GetForWindow(hwnd)? };
        let mut token = TOKEN.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(t) = token.take() {
            let _ = dtm.RemoveDataRequested(t);
        }
        // (the handler may be called from another thread: the file goes as an agile reference)
        let agile = AgileReference::new(&file)?;
        let handler = TypedEventHandler::<DataTransferManager, DataRequestedEventArgs>::new(move |_, args: Ref<DataRequestedEventArgs>| {
            let Some(args) = args.as_ref() else { return Ok(()) };
            let file: StorageFile = agile.resolve()?;
            let data = args.Request()?.Data()?;
            data.Properties()?.SetTitle(&HSTRING::from("Loner-Strike card"))?;
            let item: IStorageItem = file.cast()?;
            let items: windows_collections::IIterable<IStorageItem> = vec![Some(item)].into();
            data.SetStorageItemsReadOnly(&items)?;
            data.SetBitmap(&RandomAccessStreamReference::CreateFromFile(&file)?)?;
            Ok(())
        });
        *token = Some(dtm.DataRequested(&handler)?);
        unsafe { interop.ShowShareUIForWindow(hwnd) }
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn share_sheet(_app: &tauri::AppHandle, _path: &Path, _x: f64, _y: f64) -> Result<(), String> {
    Err(crate::i18n::Msg::new("share.native.systemHasNoShare", "This system has no share sheet. Save or copy the picture instead.").en().into())
}
