//! Le dock : une vue AppKit en verre posée au-dessus des pages, que le HTML ne peut pas recouvrir.
//! L'habillage dessine l'image de chaque bouton (icône, pastille, repère) ; ici on ne fait que les placer.
//! Les boutons sont posés devant le verre, pas dedans : au survol ils grossissent et en dépassent.
//! Masqué automatiquement, il apparaît quand le pointeur touche le bas de la fenêtre, et un instant
//! quand on change de service.

use base64::Engine;
use labpanel_core::dock_magnification;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, sel, AnyThread, ClassType, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAccessibility, NSAnimationContext, NSAutoresizingMaskOptions, NSButton, NSClickGestureRecognizer, NSEvent,
    NSEventModifierFlags, NSGestureRecognizer, NSGlassEffectView, NSImage, NSImageScaling, NSTrackingArea,
    NSTrackingAreaOptions, NSView, NSWindowOrderingMode,
};
use objc2_foundation::{NSData, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString};
use std::cell::{Cell, RefCell};
use tauri::{AppHandle, Emitter};

/// Un bouton du dock.
#[derive(serde::Deserialize)]
pub struct Item {
    id: String,
    name: String,
    tooltip: String,
    /// PNG en `data:`, un cinquième plus haut que large (le repère est en dessous de l'icône).
    image: String,
}

const ICON: f64 = 40.0;
const GAP: f64 = 6.0;
const SIDE: f64 = 10.0;
const TOP: f64 = 7.0;
const BOTTOM: f64 = 5.0;
/// Distance entre le dock et le bas de la fenêtre.
const MARGIN: f64 = 12.0;
/// Hauteur de la bande, au bas de la fenêtre, qui fait apparaître le dock masqué.
const EDGE: f64 = 6.0;

struct Ivars {
    app: AppHandle,
    ids: RefCell<Vec<String>>,
    /// Abscisse du pointeur dans la fenêtre pendant qu'il grossit les icônes.
    magnified: Cell<Option<f64>>,
    hovered: Cell<Option<usize>>,
    auto_hides: Cell<bool>,
    /// Délai avant de se masquer, en secondes.
    delay: Cell<f64>,
    /// Un masquage est programmé : bouger le pointeur ailleurs ne doit pas le repousser.
    pending: Cell<bool>,
    shown: Cell<bool>,
    /// Service affiché, pour montrer le dock un instant quand il change.
    current: RefCell<Option<String>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct Target;

    unsafe impl NSObjectProtocol for Target {}

    impl Target {
        #[unsafe(method(pick:))]
        fn pick(&self, sender: &NSButton) {
            let Some(id) = self.ivars().ids.borrow().get(sender.tag() as usize).cloned() else {
                return;
            };
            let flags = NSEvent::modifierFlags_class();
            // ⌃-clic : le clic droit des pavés tactiles.
            if flags.contains(NSEventModifierFlags::Control) {
                let _ = self.ivars().app.emit("dock-menu", id);
                return;
            }
            let beside = flags.contains(NSEventModifierFlags::Option);
            let _ = self.ivars().app.emit("dock", Pick { id, beside });
        }

        #[unsafe(method(menu:))]
        fn menu(&self, recognizer: &NSGestureRecognizer) {
            let tag = recognizer
                .view()
                .and_then(|view| view.downcast::<NSButton>().ok())
                .map(|button| button.tag());
            let id = tag.and_then(|tag| self.ivars().ids.borrow().get(tag as usize).cloned());
            if let Some(id) = id {
                let _ = self.ivars().app.emit("dock-menu", id);
            }
        }

        #[unsafe(method(mouseMoved:))]
        fn moved(&self, event: &NSEvent) {
            self.pointer(event.locationInWindow());
        }

        #[unsafe(method(mouseEntered:))]
        fn entered(&self, event: &NSEvent) {
            self.pointer(event.locationInWindow());
        }

        /// Le pointeur quitte le dock ou la fenêtre.
        #[unsafe(method(mouseExited:))]
        fn exited(&self, event: &NSEvent) {
            self.pointer(event.locationInWindow());
            if self.ivars().auto_hides.get() && self.ivars().shown.get() {
                self.hide_soon();
            }
        }

        #[unsafe(method(hideNow))]
        fn hide_now(&self) {
            self.ivars().pending.set(false);
            if self.ivars().auto_hides.get() && !self.pointer_is_over() {
                self.set_shown(false);
            }
        }
    }
);

#[derive(Clone, serde::Serialize)]
struct Pick {
    id: String,
    beside: bool,
}

impl Target {
    fn new(app: AppHandle, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            app,
            ids: RefCell::new(Vec::new()),
            magnified: Cell::new(None),
            hovered: Cell::new(None),
            auto_hides: Cell::new(true),
            delay: Cell::new(0.5),
            pending: Cell::new(false),
            shown: Cell::new(false),
            current: RefCell::new(None),
        });
        unsafe { msg_send![super(this), init] }
    }

    /// Le pointeur bouge (en coordonnées de la fenêtre, origine en bas à gauche).
    fn pointer(&self, location: NSPoint) {
        self.magnify(location);
        self.hover(location);
        if !self.ivars().auto_hides.get() {
            return;
        }
        let near = self.is_near(location);
        if !self.ivars().shown.get() {
            if location.y >= 0.0 && location.y <= EDGE {
                self.cancel_hide();
                self.set_shown(true);
            }
        } else if near {
            self.cancel_hide();
        } else {
            self.hide_soon();
        }
    }

    /// Sur le dock ou juste autour, jusqu'au bord de la fenêtre.
    fn is_near(&self, location: NSPoint) -> bool {
        DOCK.with(|dock| {
            let Ok(dock) = dock.try_borrow() else {
                return false;
            };
            let Some(dock) = dock.as_ref() else {
                return false;
            };
            let frame = dock.root.frame();
            location.y >= 0.0
                && location.y <= MARGIN + frame.size.height + 10.0
                && location.x >= frame.origin.x - 24.0
                && location.x <= frame.origin.x + frame.size.width + 24.0
        })
    }

    fn pointer_is_over(&self) -> bool {
        let location = DOCK.with(|dock| {
            let dock = dock.try_borrow().ok()?;
            Some(dock.as_ref()?.root.window()?.mouseLocationOutsideOfEventStream())
        });
        location.is_some_and(|location| self.is_near(location))
    }

    /// Grossit les icônes autour du pointeur, ou les rend à leur taille quand il quitte le dock.
    fn magnify(&self, location: NSPoint) {
        DOCK.with(|dock| {
            let Ok(dock) = dock.try_borrow() else {
                return;
            };
            let Some(dock) = dock.as_ref() else {
                return;
            };
            let frame = dock.root.frame();
            let over = self.ivars().shown.get()
                && location.x >= frame.origin.x
                && location.x <= frame.origin.x + frame.size.width
                && location.y >= MARGIN
                && location.y <= MARGIN + frame.size.height;
            let pointer = over.then_some(location.x);
            let before = self.ivars().magnified.replace(pointer);
            if before.is_none() && pointer.is_none() {
                return;
            }
            // En douceur à l'arrivée et au départ ; entre les deux, les icônes suivent le pointeur.
            if before.is_none() || pointer.is_none() {
                animate(0.12, || arrange(dock, pointer));
            } else {
                arrange(dock, pointer);
            }
        });
    }

    /// Signale à l'habillage le service survolé, pour que la barre du haut le nomme.
    fn hover(&self, location: NSPoint) {
        let index = DOCK.with(|dock| {
            let dock = dock.try_borrow().ok()?;
            let dock = dock.as_ref()?;
            let point = dock.root.convertPoint_fromView(location, None);
            if !self.ivars().shown.get() || point.y < 0.0 || point.y > dock.root.bounds().size.height {
                return None;
            }
            dock.buttons.iter().position(|button| {
                let frame = button.frame();
                point.x >= frame.origin.x - GAP / 2.0 && point.x < frame.origin.x + frame.size.width + GAP / 2.0
            })
        });
        let index = index.filter(|i| *i < self.ivars().ids.borrow().len());
        if index == self.ivars().hovered.replace(index) {
            return;
        }
        let id = index.and_then(|i| self.ivars().ids.borrow().get(i).cloned());
        let _ = self.ivars().app.emit("dock-hover", id);
    }

    /// Programme le masquage après le délai choisi, s'il ne l'est pas déjà.
    fn hide_soon(&self) {
        if !self.ivars().pending.get() {
            self.hide_after(self.ivars().delay.get());
        }
    }

    fn hide_after(&self, seconds: f64) {
        self.cancel_hide();
        self.ivars().pending.set(true);
        let none: Option<&AnyObject> = None;
        let _: () = unsafe { msg_send![self, performSelector: sel!(hideNow), withObject: none, afterDelay: seconds] };
    }

    fn cancel_hide(&self) {
        self.ivars().pending.set(false);
        let none: Option<&AnyObject> = None;
        let _: () = unsafe {
            msg_send![Self::class(), cancelPreviousPerformRequestsWithTarget: self, selector: sel!(hideNow), object: none]
        };
    }

    /// Fait glisser le dock dans la fenêtre ou sous son bord.
    fn set_shown(&self, shown: bool) {
        if self.ivars().shown.replace(shown) == shown {
            return;
        }
        self.ivars().magnified.set(None);
        DOCK.with(|dock| {
            let Ok(dock) = dock.try_borrow() else {
                return;
            };
            let Some(dock) = dock.as_ref() else {
                return;
            };
            let Some(window_content) = (unsafe { dock.root.superview() }) else {
                return;
            };
            animate(0.22, || {
                arrange(dock, None);
                let mut frame = dock.root.frame();
                frame.origin.y = vertical(&window_content, frame.size.height, shown);
                dock.root.setFrame(frame);
            });
        });
    }
}

/// Anime les déplacements de vues faits par `change`.
fn animate(seconds: f64, change: impl FnOnce()) {
    NSAnimationContext::beginGrouping();
    let animation = NSAnimationContext::currentContext();
    animation.setDuration(seconds);
    animation.setAllowsImplicitAnimation(true);
    change();
    NSAnimationContext::endGrouping();
}

/// Place les boutons et ajuste la largeur du dock, qui reste centré. Chaque icône grossit selon
/// la distance du pointeur à sa place au repos : la mise en page ne fait pas bouger sa propre mesure.
fn arrange(dock: &Dock, pointer: Option<f64>) {
    let Some(window_content) = (unsafe { dock.root.superview() }) else {
        return;
    };
    let window_width = window_content.bounds().size.width;
    let count = dock.buttons.len() as f64;
    let slot = dock.icon + GAP;
    let rest_left = (window_width - (count * slot - GAP + 2.0 * SIDE)) / 2.0;
    let mut x = SIDE;
    for (index, button) in dock.buttons.iter().enumerate() {
        let center = rest_left + SIDE + index as f64 * slot + dock.icon / 2.0;
        let scale = pointer.map_or(1.0, |pointer| dock_magnification((pointer - center) / slot));
        let width = dock.icon * scale;
        button.setFrame(NSRect::new(NSPoint::new(x, BOTTOM), NSSize::new(width, width * 1.2)));
        x += width + GAP;
    }
    let width = x - GAP + SIDE;
    let mut frame = dock.root.frame();
    frame.origin.x = ((window_width - width) / 2.0).round();
    frame.size.width = width;
    dock.root.setFrame(frame);
    dock.glass.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), frame.size));
}

/// Ordonnée du dock, affiché ou rangé sous le bord de la fenêtre.
fn vertical(window_content: &NSView, height: f64, shown: bool) -> f64 {
    let bottom = if shown { MARGIN } else { -height - 8.0 };
    if window_content.isFlipped() {
        window_content.bounds().size.height - height - bottom
    } else {
        bottom
    }
}

struct Dock {
    /// Porte le verre et les boutons ; c'est elle qu'on déplace.
    root: Retained<NSView>,
    glass: Retained<NSGlassEffectView>,
    buttons: Vec<Retained<NSButton>>,
    /// Largeur d'une icône au repos, qui diminue quand les services sont nombreux.
    icon: f64,
    target: Retained<Target>,
}

thread_local! {
    static DOCK: RefCell<Option<Dock>> = const { RefCell::new(None) };
}

fn create(app: &AppHandle, window_content: &NSView, mtm: MainThreadMarker) -> Dock {
    let zero = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(0.0, 0.0));
    let root = NSView::initWithFrame(NSView::alloc(mtm), zero);
    // Les icônes grossies dépassent par le haut.
    root.setClipsToBounds(false);
    let glass = NSGlassEffectView::initWithFrame(NSGlassEffectView::alloc(mtm), zero);
    glass.setCornerRadius(22.0);
    glass.setContentView(Some(&NSView::initWithFrame(NSView::alloc(mtm), zero)));
    root.addSubview(&glass);
    let target = Target::new(app.clone(), mtm);

    // Sur toute la fenêtre, pour suivre le pointeur au-dessus des pages comme du dock.
    let options = NSTrackingAreaOptions::MouseEnteredAndExited
        | NSTrackingAreaOptions::MouseMoved
        | NSTrackingAreaOptions::ActiveAlways
        | NSTrackingAreaOptions::InVisibleRect;
    let owner: &AnyObject = &target;
    let area = unsafe {
        NSTrackingArea::initWithRect_options_owner_userInfo(NSTrackingArea::alloc(), zero, options, Some(owner), None)
    };
    window_content.addTrackingArea(&area);
    Dock {
        root,
        glass,
        buttons: Vec::new(),
        icon: ICON,
        target,
    }
}

fn image(data_url: &str, size: NSSize) -> Option<Retained<NSImage>> {
    let encoded = data_url.split_once(',')?.1;
    let png = base64::engine::general_purpose::STANDARD.decode(encoded).ok()?;
    let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&png))?;
    image.setSize(size);
    Some(image)
}

/// Refait le dock avec ces boutons ; une liste vide le retire de l'écran.
pub fn update(
    app: &AppHandle,
    window_content: &NSView,
    items: &[Item],
    auto_hides: bool,
    delay: f64,
    current: Option<&str>,
) {
    let mtm = MainThreadMarker::new().expect("AppKit s'utilise sur le fil principal");
    // Montré un instant, une fois relâché l'emprunt du dock.
    let mut flash = None;
    DOCK.with(|dock| {
        let mut dock = dock.borrow_mut();
        if items.is_empty() {
            if let Some(dock) = dock.as_ref() {
                dock.root.setHidden(true);
                dock.target.ivars().hovered.set(None);
                dock.target.ivars().magnified.set(None);
            }
            return;
        }
        let dock = dock.get_or_insert_with(|| create(app, window_content, mtm));
        let bounds = window_content.bounds().size;
        let count = items.len() as f64;
        // Les marges de la fenêtre comprises, tous les boutons doivent tenir.
        let icon = ((bounds.width - 48.0) / count - GAP).floor().clamp(20.0, ICON);
        let size = NSSize::new(icon, icon * 1.2);
        let width = count * icon + (count - 1.0) * GAP + 2.0 * SIDE;
        let height = size.height + TOP + BOTTOM;

        for button in dock.buttons.drain(..) {
            button.removeFromSuperview();
        }
        let target: &AnyObject = &dock.target;
        for (index, item) in items.iter().enumerate() {
            let Some(image) = image(&item.image, size) else {
                continue;
            };
            let button =
                unsafe { NSButton::buttonWithImage_target_action(&image, Some(target), Some(sel!(pick:)), mtm) };
            button.setBordered(false);
            button.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
            // Le clavier reste dans la page.
            button.setRefusesFirstResponder(true);
            button.setTag(index as isize);
            let right_click = unsafe {
                NSClickGestureRecognizer::initWithTarget_action(
                    NSClickGestureRecognizer::alloc(mtm),
                    Some(target),
                    Some(sel!(menu:)),
                )
            };
            right_click.setButtonMask(0x2);
            button.addGestureRecognizer(&right_click);
            button.setToolTip(Some(&NSString::from_str(&item.tooltip)));
            button.setAccessibilityLabel(Some(&NSString::from_str(&item.name)));
            dock.root.addSubview(&button);
            dock.buttons.push(button);
        }
        let ivars = dock.target.ivars();
        *ivars.ids.borrow_mut() = items.iter().map(|item| item.id.clone()).collect();

        let changed = ivars.current.borrow().as_deref() != current;
        *ivars.current.borrow_mut() = current.map(str::to_owned);
        ivars.auto_hides.set(auto_hides);
        ivars.delay.set(delay.clamp(0.1, 10.0));
        let shown = !auto_hides || changed || ivars.shown.get();
        ivars.shown.set(shown);
        if auto_hides && changed {
            flash = Some(dock.target.clone());
        }

        let flipped = window_content.isFlipped();
        let pointer = ivars.magnified.get().filter(|_| shown);
        let y = vertical(window_content, height, shown);
        dock.root.setFrame(NSRect::new(
            NSPoint::new(((bounds.width - width) / 2.0).round(), y),
            NSSize::new(width, height),
        ));
        // Il reste centré en bas pendant qu'on redimensionne la fenêtre.
        let bottom = if flipped {
            NSAutoresizingMaskOptions::ViewMinYMargin
        } else {
            NSAutoresizingMaskOptions::ViewMaxYMargin
        };
        dock.root.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewMinXMargin | NSAutoresizingMaskOptions::ViewMaxXMargin | bottom,
        );
        dock.root.setHidden(false);
        raise_view(window_content, &dock.root);
        dock.icon = icon;
        arrange(dock, pointer);
    });
    if let Some(target) = flash {
        target.hide_after(1.2);
    }
}

pub(super) fn raise_view(window_content: &NSView, view: &NSView) {
    window_content.addSubview_positioned_relativeTo(view, NSWindowOrderingMode::Above, None);
}

/// Hauteur de la fenêtre occupée par le dock, s'il est affiché.
pub(super) fn top() -> Option<f64> {
    DOCK.with(|dock| {
        let dock = dock.borrow();
        let dock = dock.as_ref()?;
        let visible = !dock.root.isHidden() && dock.target.ivars().shown.get();
        visible.then(|| MARGIN + dock.root.frame().size.height)
    })
}

/// Une page vient d'être ajoutée à la fenêtre : le dock repasse devant.
pub fn raise(window_content: &NSView) {
    DOCK.with(|dock| {
        if let Some(dock) = dock.borrow().as_ref() {
            raise_view(window_content, &dock.root);
        }
    });
}
