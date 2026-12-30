//! Message bref en bas au centre, comme le toast des autres apps Aervorn (`.toast` d'`aervorn-ui`). C'est une vue
//! AppKit : le HTML ne peut pas recouvrir les pages. L'habillage décide du texte et de la durée.

use objc2::rc::Retained;
use objc2::{define_class, msg_send, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAppearanceCustomization, NSAutoresizingMaskOptions, NSBox, NSBoxType, NSColor, NSFont, NSShadow, NSTextAlignment,
    NSTextField, NSTitlePosition, NSView,
};
use objc2_foundation::{NSObjectProtocol, NSPoint, NSRect, NSSize, NSString};
use std::cell::RefCell;

const BOTTOM: f64 = 20.0;
/// Distance avec le dock, quand il est affiché.
const ABOVE_DOCK: f64 = 10.0;
const PADDING: NSSize = NSSize::new(16.0, 9.0);
/// Part de la largeur de la fenêtre, au plus.
const MAX_WIDTH: f64 = 0.7;

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    struct Root;

    unsafe impl NSObjectProtocol for Root {}

    impl Root {
        /// Les clics vont à la page en dessous.
        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, _point: NSPoint) -> Option<Retained<NSView>> {
            None
        }
    }
);

struct Toast {
    root: Retained<Root>,
    card: Retained<NSBox>,
    label: Retained<NSTextField>,
}

thread_local! {
    static TOAST: RefCell<Option<Toast>> = const { RefCell::new(None) };
}

fn create(mtm: MainThreadMarker) -> Toast {
    let zero = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(0.0, 0.0));
    let root: Retained<Root> = unsafe { msg_send![Root::alloc(mtm), initWithFrame: zero] };
    root.setWantsLayer(true);
    root.setClipsToBounds(false);
    let card = NSBox::initWithFrame(NSBox::alloc(mtm), zero);
    card.setBoxType(NSBoxType::Custom);
    card.setTitlePosition(NSTitlePosition::NoTitle);
    card.setBorderWidth(1.0);
    card.setCornerRadius(12.0);
    let label = NSTextField::wrappingLabelWithString(&NSString::from_str(""), mtm);
    label.setFont(Some(&NSFont::systemFontOfSize(13.0)));
    label.setAlignment(NSTextAlignment::Center);
    label.setSelectable(false);
    root.addSubview(&card);
    root.addSubview(&label);
    Toast { root, card, label }
}

fn gray(white: f64, alpha: f64) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(white, white, white, alpha)
}

/// Les couleurs d'`aervorn-ui` : `--bg-elevated`, `--text`, `--separator` et `--shadow-panel`.
fn paint(toast: &Toast, dark: bool) {
    let color = |hex: u32| {
        let part = |shift: u32| f64::from((hex >> shift) & 0xff) / 255.0;
        NSColor::colorWithSRGBRed_green_blue_alpha(part(16), part(8), part(0), 1.0)
    };
    let (background, text, border, shade) = if dark {
        (0x252523, 0xecebe8, gray(1.0, 0.08), 0.4)
    } else {
        (0xffffff, 0x1f1f1d, gray(0.0, 0.08), 0.12)
    };
    toast.card.setFillColor(&color(background));
    toast.card.setBorderColor(&border);
    toast.label.setTextColor(Some(&color(text)));
    let shadow = NSShadow::new();
    shadow.setShadowColor(Some(&gray(0.0, shade)));
    shadow.setShadowOffset(NSSize::new(0.0, -10.0));
    shadow.setShadowBlurRadius(24.0);
    toast.root.setShadow(Some(&shadow));
}

/// Affiche `text` à la place du message précédent ; vide, retire le message.
pub fn show(window_content: &NSView, text: &str) {
    let mtm = MainThreadMarker::new().expect("AppKit s'utilise sur le fil principal");
    TOAST.with(|toast| {
        let mut toast = toast.borrow_mut();
        if text.is_empty() {
            if let Some(toast) = toast.as_ref() {
                toast.root.setHidden(true);
            }
            return;
        }
        let toast = toast.get_or_insert_with(|| create(mtm));
        let dark = window_content.effectiveAppearance().name().to_string().contains("Dark");
        paint(toast, dark);

        let window = window_content.bounds().size;
        let widest = (window.width * MAX_WIDTH - 2.0 * PADDING.width).floor();
        toast.label.setStringValue(&NSString::from_str(text));
        toast.label.setPreferredMaxLayoutWidth(widest);
        let fit = toast.label.sizeThatFits(NSSize::new(widest, 10_000.0));
        let inner = NSSize::new((fit.width.ceil() + 1.0).min(widest), fit.height.ceil());
        let size = NSSize::new(inner.width + 2.0 * PADDING.width, inner.height + 2.0 * PADDING.height);
        toast.card.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
        toast
            .label
            .setFrame(NSRect::new(NSPoint::new(PADDING.width, PADDING.height), inner));

        let bottom = super::dock::top().map_or(BOTTOM, |top| top + ABOVE_DOCK);
        let flipped = window_content.isFlipped();
        let y = if flipped {
            window.height - size.height - bottom
        } else {
            bottom
        };
        let x = ((window.width - size.width) / 2.0).round();
        toast.root.setFrame(NSRect::new(NSPoint::new(x, y), size));
        // Il reste centré en bas pendant qu'on redimensionne la fenêtre.
        let below = if flipped {
            NSAutoresizingMaskOptions::ViewMinYMargin
        } else {
            NSAutoresizingMaskOptions::ViewMaxYMargin
        };
        toast.root.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewMinXMargin | NSAutoresizingMaskOptions::ViewMaxXMargin | below,
        );
        toast.root.setHidden(false);
        super::dock::raise_view(window_content, &toast.root);
    });
}

/// Une page ou le dock vient de passer devant : le message affiché repasse par-dessus.
pub fn raise(window_content: &NSView) {
    TOAST.with(|toast| {
        if let Some(toast) = toast.borrow().as_ref().filter(|toast| !toast.root.isHidden()) {
            super::dock::raise_view(window_content, &toast.root);
        }
    });
}
