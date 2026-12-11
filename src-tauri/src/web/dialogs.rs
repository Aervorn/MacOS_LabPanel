//! Fenêtres demandées par les pages : alertes JavaScript, mot de passe HTTP, choix de fichiers.

use labpanel_core::tr;
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAlert, NSAlertFirstButtonReturn, NSModalResponseOK, NSOpenPanel, NSSecureTextField, NSTextField, NSView,
};
use objc2_foundation::{NSArray, NSPoint, NSRect, NSSize, NSString, NSURL};

fn alert(title: &str, message: &str, cancellable: bool, mtm: MainThreadMarker) -> Retained<NSAlert> {
    let alert = NSAlert::new(mtm);
    alert.setMessageText(&NSString::from_str(title));
    alert.setInformativeText(&NSString::from_str(message));
    alert.addButtonWithTitle(&NSString::from_str(&tr("OK")));
    if cancellable {
        alert.addButtonWithTitle(&NSString::from_str(&tr("Annuler")));
    }
    alert
}

fn field_frame(y: f64) -> NSRect {
    NSRect::new(NSPoint::new(0.0, y), NSSize::new(260.0, 24.0))
}

pub fn message(host: &str, text: &str, mtm: MainThreadMarker) {
    alert(host, text, false, mtm).runModal();
}

pub fn confirm(host: &str, text: &str, mtm: MainThreadMarker) -> bool {
    alert(host, text, true, mtm).runModal() == NSAlertFirstButtonReturn
}

pub fn prompt(host: &str, text: &str, default: &str, mtm: MainThreadMarker) -> Option<String> {
    let dialog = alert(host, text, true, mtm);
    let field = NSTextField::initWithFrame(NSTextField::alloc(mtm), field_frame(0.0));
    field.setStringValue(&NSString::from_str(default));
    dialog.setAccessoryView(Some(&field));
    (dialog.runModal() == NSAlertFirstButtonReturn).then(|| field.stringValue().to_string())
}

/// Authentification HTTP (Basic / Digest).
pub fn credentials(host: &str, mtm: MainThreadMarker) -> Option<(String, String)> {
    let dialog = alert(
        host,
        &tr("Ce site demande un identifiant et un mot de passe."),
        true,
        mtm,
    );
    let container = NSView::initWithFrame(
        NSView::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(260.0, 56.0)),
    );
    let user = NSTextField::initWithFrame(NSTextField::alloc(mtm), field_frame(32.0));
    user.setPlaceholderString(Some(&NSString::from_str(&tr("Identifiant"))));
    let password = NSSecureTextField::initWithFrame(NSSecureTextField::alloc(mtm), field_frame(0.0));
    password.setPlaceholderString(Some(&NSString::from_str(&tr("Mot de passe"))));
    container.addSubview(&user);
    container.addSubview(&password);
    dialog.setAccessoryView(Some(&container));
    (dialog.runModal() == NSAlertFirstButtonReturn)
        .then(|| (user.stringValue().to_string(), password.stringValue().to_string()))
}

pub fn choose_files(multiple: bool, directories: bool, mtm: MainThreadMarker) -> Option<Retained<NSArray<NSURL>>> {
    let panel = NSOpenPanel::openPanel(mtm);
    panel.setCanChooseFiles(true);
    panel.setAllowsMultipleSelection(multiple);
    panel.setCanChooseDirectories(directories);
    (panel.runModal() == NSModalResponseOK).then(|| panel.URLs())
}
