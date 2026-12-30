//! Délégué d'une page et de ses fenêtres surgissantes : ce que Tauri ne gère pas
//! (certificats, mots de passe HTTP, erreurs, dialogues, pop-ups, connexion automatique).

use super::{dialogs, keychain};
use crate::certificates;
use block2::DynBlock;
use core_foundation::base::TCFType;
use labpanel_core::{
    is_benign_error, is_certificate_error, tr, unique_destination, AutoLogin, AutoSubmitGuard, CertificateCheck,
    CrashGuard, Service,
};
use objc2::encode::{Encoding, RefEncode};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, ProtocolObject};
use objc2::{define_class, msg_send, ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, Message};
use objc2_app_kit::{
    NSBackingStoreType, NSEventModifierFlags, NSWindow, NSWindowDelegate, NSWindowStyleMask, NSWorkspace,
};
use objc2_foundation::{
    NSArray, NSData, NSDictionary, NSError, NSHTTPURLResponse, NSNotification, NSNumber, NSObject, NSObjectProtocol,
    NSPoint, NSRect, NSSize, NSString, NSURLAuthenticationChallenge, NSURLCredential, NSURLCredentialPersistence,
    NSURLResponse, NSURLSessionAuthChallengeDisposition, NSURL,
};
use objc2_web_kit::{
    WKDownload, WKDownloadDelegate, WKFrameInfo, WKNavigation, WKNavigationAction, WKNavigationActionPolicy,
    WKNavigationDelegate, WKNavigationResponse, WKNavigationResponsePolicy, WKNavigationType, WKOpenPanelParameters,
    WKScriptMessage, WKScriptMessageHandlerWithReply, WKUIDelegate, WKUserContentController, WKWebView,
    WKWebViewConfiguration, WKWindowFeatures,
};
use std::cell::{Cell, RefCell};
use std::ptr::{null, null_mut};
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager};

/// `SecTrustRef`, absent des liaisons Foundation : déclaré avec son encodage Objective-C exact.
#[repr(C)]
struct SecTrust {
    _private: [u8; 0],
}
unsafe impl RefEncode for SecTrust {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("__SecTrust", &[]));
}

struct Popup {
    window: Retained<NSWindow>,
    view: Retained<WKWebView>,
    closed: bool,
}

pub struct Ivars {
    app: AppHandle,
    service: RefCell<Service>,
    main: Cell<*const WKWebView>,
    loaded: Cell<bool>,
    guard: RefCell<AutoSubmitGuard>,
    credential: RefCell<Option<(String, String)>>,
    popups: RefCell<Vec<Popup>>,
    /// Plantages de la page, et de ses fenêtres surgissantes.
    crashes: RefCell<CrashGuard>,
    popup_crashes: RefCell<CrashGuard>,
    /// Certificat refusé depuis le début du chargement, parce qu'il n'est plus celui qu'on a retenu.
    changed: RefCell<Option<CertificateChange>>,
    /// Téléchargements en cours : la page n'est pas déchargée tant qu'il en reste.
    downloads: Cell<u32>,
}

type TrustHandler = DynBlock<dyn Fn(NSURLSessionAuthChallengeDisposition, *mut NSURLCredential)>;

/// Un certificat a remplacé celui qu'on a retenu pour cette adresse.
#[derive(Clone, serde::Serialize)]
struct CertificateChange {
    address: String,
    known: String,
    current: String,
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct PageError {
    message: String,
    /// Code d'erreur de macOS, s'il y en a un.
    code: Option<isize>,
    certificate: bool,
    change: Option<CertificateChange>,
}

#[derive(Clone, serde::Serialize)]
struct PageState {
    id: String,
    loading: bool,
    error: Option<PageError>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    pub struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl WKNavigationDelegate for Delegate {
        #[unsafe(method(webView:didStartProvisionalNavigation:))]
        fn did_start(&self, view: &WKWebView, _navigation: Option<&WKNavigation>) {
            if self.is_main(view) {
                *self.ivars().changed.borrow_mut() = None;
                self.report(true, None);
            }
        }

        #[unsafe(method(webView:didFinishNavigation:))]
        fn did_finish(&self, view: &WKWebView, _navigation: Option<&WKNavigation>) {
            if self.is_main(view) {
                self.ivars().loaded.set(true);
                // La page a pu finir de charger alors qu'un certificat était refusé sur un autre port.
                self.report(false, self.change_error());
            }
        }

        #[unsafe(method(webView:didFailProvisionalNavigation:withError:))]
        fn did_fail_provisional(&self, view: &WKWebView, _navigation: Option<&WKNavigation>, error: &NSError) {
            self.failed(view, error);
        }

        #[unsafe(method(webView:didFailNavigation:withError:))]
        fn did_fail(&self, view: &WKWebView, _navigation: Option<&WKNavigation>, error: &NSError) {
            self.failed(view, error);
        }

        #[unsafe(method(webViewWebContentProcessDidTerminate:))]
        fn process_terminated(&self, view: &WKWebView) {
            self.crashed(view);
        }

        #[unsafe(method(webView:didReceiveAuthenticationChallenge:completionHandler:))]
        fn challenge(
            &self,
            _view: &WKWebView,
            challenge: &NSURLAuthenticationChallenge,
            handler: &DynBlock<dyn Fn(NSURLSessionAuthChallengeDisposition, *mut NSURLCredential)>,
        ) {
            let space = challenge.protectionSpace();
            let method = space.authenticationMethod().to_string();
            let host = space.host().to_string();
            let default = NSURLSessionAuthChallengeDisposition::PerformDefaultHandling;

            match method.as_str() {
                "NSURLAuthenticationMethodServerTrust" => {
                    let accepts = self.ivars().service.borrow().allows_self_signed_certificate;
                    if accepts && self.is_service_host(&host) {
                        let trust: *const SecTrust = unsafe { msg_send![&*space, serverTrust] };
                        let address = format!("{}:{}", host.to_lowercase(), space.port());
                        if !trust.is_null() && self.check_certificate(trust, address, handler) {
                            return;
                        }
                    }
                    handler.call((default, null_mut()));
                }
                "NSURLAuthenticationMethodHTTPBasic" | "NSURLAuthenticationMethodHTTPDigest" => {
                    let answer = (challenge.previousFailureCount() < 3)
                        .then(|| dialogs::credentials(&host, self.mtm()))
                        .flatten();
                    match answer {
                        Some((user, password)) => {
                            let credential = NSURLCredential::credentialWithUser_password_persistence(
                                &NSString::from_str(&user),
                                &NSString::from_str(&password),
                                NSURLCredentialPersistence::ForSession,
                            );
                            handler.call((
                                NSURLSessionAuthChallengeDisposition::UseCredential,
                                Retained::as_ptr(&credential) as *mut _,
                            ));
                        }
                        None => handler.call((
                            NSURLSessionAuthChallengeDisposition::CancelAuthenticationChallenge,
                            null_mut(),
                        )),
                    }
                }
                _ => handler.call((default, null_mut())),
            }
        }

        #[unsafe(method(webView:decidePolicyForNavigationAction:decisionHandler:))]
        fn decide_action(
            &self,
            _view: &WKWebView,
            action: &WKNavigationAction,
            handler: &DynBlock<dyn Fn(WKNavigationActionPolicy)>,
        ) {
            if unsafe { action.shouldPerformDownload() } {
                handler.call((WKNavigationActionPolicy::Download,));
                return;
            }
            let url = unsafe { action.request() }.URL();
            if let Some(url) = &url {
                let scheme = url.scheme().map(|s| s.to_string().to_lowercase()).unwrap_or_default();
                // mailto:, ssh:… : confiés à macOS
                let foreign = !["http", "https", "about", "blob", "data", "file"].contains(&scheme.as_str());
                // ⌘-clic sur un lien : navigateur par défaut
                let command_click = unsafe { action.navigationType() } == WKNavigationType::LinkActivated
                    && unsafe { action.modifierFlags() }.contains(NSEventModifierFlags::Command);
                if foreign || command_click {
                    NSWorkspace::sharedWorkspace().openURL(url);
                    handler.call((WKNavigationActionPolicy::Cancel,));
                    return;
                }
            }
            handler.call((WKNavigationActionPolicy::Allow,));
        }

        #[unsafe(method(webView:decidePolicyForNavigationResponse:decisionHandler:))]
        fn decide_response(
            &self,
            _view: &WKWebView,
            response: &WKNavigationResponse,
            handler: &DynBlock<dyn Fn(WKNavigationResponsePolicy)>,
        ) {
            let attachment = unsafe { response.response() }
                .downcast::<NSHTTPURLResponse>()
                .ok()
                .and_then(|http| http.valueForHTTPHeaderField(&NSString::from_str("Content-Disposition")))
                .is_some_and(|d| d.to_string().to_lowercase().starts_with("attachment"));
            let download =
                !unsafe { response.canShowMIMEType() } || (attachment && unsafe { response.isForMainFrame() });
            handler.call((if download {
                WKNavigationResponsePolicy::Download
            } else {
                WKNavigationResponsePolicy::Allow
            },));
        }

        #[unsafe(method(webView:navigationAction:didBecomeDownload:))]
        fn action_became_download(&self, _view: &WKWebView, _action: &WKNavigationAction, download: &WKDownload) {
            self.ivars().downloads.set(self.ivars().downloads.get() + 1);
            unsafe { download.setDelegate(Some(ProtocolObject::from_ref(self))) };
        }

        #[unsafe(method(webView:navigationResponse:didBecomeDownload:))]
        fn response_became_download(&self, _view: &WKWebView, _response: &WKNavigationResponse, download: &WKDownload) {
            self.ivars().downloads.set(self.ivars().downloads.get() + 1);
            unsafe { download.setDelegate(Some(ProtocolObject::from_ref(self))) };
        }
    }

    unsafe impl WKDownloadDelegate for Delegate {
        #[unsafe(method(download:decideDestinationUsingResponse:suggestedFilename:completionHandler:))]
        fn destination(
            &self,
            _download: &WKDownload,
            _response: &NSURLResponse,
            suggested: &NSString,
            handler: &DynBlock<dyn Fn(*mut NSURL)>,
        ) {
            match self.ivars().app.path().download_dir() {
                Ok(folder) => {
                    let path = unique_destination(&folder, &suggested.to_string());
                    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
                    handler.call((Retained::as_ptr(&url) as *mut _,));
                }
                Err(_) => handler.call((null_mut(),)),
            }
        }

        #[unsafe(method(downloadDidFinish:))]
        fn download_finished(&self, _download: &WKDownload) {
            self.ivars()
                .downloads
                .set(self.ivars().downloads.get().saturating_sub(1));
            let _ = self.ivars().app.emit("download", true);
        }

        #[unsafe(method(download:didFailWithError:resumeData:))]
        fn download_failed(&self, _download: &WKDownload, _error: &NSError, _resume: Option<&NSData>) {
            self.ivars()
                .downloads
                .set(self.ivars().downloads.get().saturating_sub(1));
            let _ = self.ivars().app.emit("download", false);
        }
    }

    unsafe impl WKUIDelegate for Delegate {
        // window.open() : console noVNC de Proxmox, visionneuses de DSM…
        #[unsafe(method_id(webView:createWebViewWithConfiguration:forNavigationAction:windowFeatures:))]
        fn create_popup(
            &self,
            _view: &WKWebView,
            configuration: &WKWebViewConfiguration,
            action: &WKNavigationAction,
            features: &WKWindowFeatures,
        ) -> Option<Retained<WKWebView>> {
            self.popup_for(configuration, action, features)
        }

        #[unsafe(method(webViewDidClose:))]
        fn did_close(&self, view: &WKWebView) {
            let window = self
                .ivars()
                .popups
                .borrow()
                .iter()
                .find(|p| std::ptr::eq(&*p.view, view))
                .map(|p| p.window.clone());
            if let Some(window) = window {
                window.close();
            }
        }

        #[unsafe(method(webView:runJavaScriptAlertPanelWithMessage:initiatedByFrame:completionHandler:))]
        fn alert_panel(
            &self,
            _view: &WKWebView,
            message: &NSString,
            frame: &WKFrameInfo,
            handler: &DynBlock<dyn Fn()>,
        ) {
            dialogs::message(&frame_host(frame), &message.to_string(), self.mtm());
            handler.call(());
        }

        #[unsafe(method(webView:runJavaScriptConfirmPanelWithMessage:initiatedByFrame:completionHandler:))]
        fn confirm_panel(
            &self,
            _view: &WKWebView,
            message: &NSString,
            frame: &WKFrameInfo,
            handler: &DynBlock<dyn Fn(Bool)>,
        ) {
            let accepted = dialogs::confirm(&frame_host(frame), &message.to_string(), self.mtm());
            handler.call((Bool::new(accepted),));
        }

        #[unsafe(method(webView:runJavaScriptTextInputPanelWithPrompt:defaultText:initiatedByFrame:completionHandler:))]
        fn prompt_panel(
            &self,
            _view: &WKWebView,
            prompt: &NSString,
            default: Option<&NSString>,
            frame: &WKFrameInfo,
            handler: &DynBlock<dyn Fn(*mut NSString)>,
        ) {
            let default = default.map(|s| s.to_string()).unwrap_or_default();
            match dialogs::prompt(&frame_host(frame), &prompt.to_string(), &default, self.mtm()) {
                Some(text) => {
                    let text = NSString::from_str(&text);
                    handler.call((Retained::as_ptr(&text) as *mut _,));
                }
                None => handler.call((null_mut(),)),
            }
        }

        #[unsafe(method(webView:runOpenPanelWithParameters:initiatedByFrame:completionHandler:))]
        fn open_panel(
            &self,
            _view: &WKWebView,
            parameters: &WKOpenPanelParameters,
            _frame: &WKFrameInfo,
            handler: &DynBlock<dyn Fn(*mut NSArray<NSURL>)>,
        ) {
            let (multiple, directories) =
                unsafe { (parameters.allowsMultipleSelection(), parameters.allowsDirectories()) };
            match dialogs::choose_files(multiple, directories, self.mtm()) {
                Some(urls) => handler.call((Retained::as_ptr(&urls) as *mut _,)),
                None => handler.call((null_mut(),)),
            }
        }
    }

    unsafe impl NSWindowDelegate for Delegate {
        #[unsafe(method(windowWillClose:))]
        fn window_will_close(&self, notification: &NSNotification) {
            let Some(object) = notification.object() else { return };
            let closing = Retained::as_ptr(&object) as *const u8;
            let view = self
                .ivars()
                .popups
                .borrow_mut()
                .iter_mut()
                .find(|p| Retained::as_ptr(&p.window) as *const u8 == closing)
                .map(|p| {
                    p.closed = true;
                    p.view.clone()
                });
            // Coupe la connexion d'une console restée ouverte.
            if let Some(view) = view {
                unsafe { view.loadHTMLString_baseURL(&NSString::from_str(""), None) };
            }
        }
    }

    unsafe impl WKScriptMessageHandlerWithReply for Delegate {
        #[unsafe(method(userContentController:didReceiveScriptMessage:replyHandler:))]
        fn script_message(
            &self,
            _controller: &WKUserContentController,
            message: &WKScriptMessage,
            handler: &DynBlock<dyn Fn(*mut AnyObject, *mut NSString)>,
        ) {
            match self.autofill_reply(message) {
                Some(reply) => handler.call((Retained::as_ptr(&reply) as *const AnyObject as *mut _, null_mut())),
                None => handler.call((null::<AnyObject>() as *mut _, null_mut())),
            }
        }
    }
);

fn frame_host(frame: &WKFrameInfo) -> String {
    unsafe { frame.securityOrigin().host() }.to_string()
}

fn boolean(value: bool) -> Retained<AnyObject> {
    NSNumber::numberWithBool(value).into_super().into_super().into_super()
}

fn string(value: &str) -> Retained<AnyObject> {
    NSString::from_str(value).into_super().into_super()
}

fn dictionary(entries: Vec<(&str, Retained<AnyObject>)>) -> Retained<NSDictionary<NSString, AnyObject>> {
    let keys: Vec<Retained<NSString>> = entries.iter().map(|(k, _)| NSString::from_str(k)).collect();
    let keys: Vec<&NSString> = keys.iter().map(|k| &**k).collect();
    let values: Vec<Retained<AnyObject>> = entries.into_iter().map(|(_, v)| v).collect();
    NSDictionary::from_retained_objects(&keys, &values)
}

impl Delegate {
    pub fn new(app: AppHandle, service: Service, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            app,
            service: RefCell::new(service),
            main: Cell::new(null()),
            loaded: Cell::new(false),
            guard: RefCell::new(AutoSubmitGuard::default()),
            credential: RefCell::new(None),
            popups: RefCell::new(Vec::new()),
            crashes: RefCell::new(CrashGuard::default()),
            popup_crashes: RefCell::new(CrashGuard::default()),
            changed: RefCell::new(None),
            downloads: Cell::new(0),
        });
        unsafe { msg_send![super(this), init] }
    }

    /// Réglages modifiés sans que la page soit à recréer. Rend l'ancien mode de connexion automatique.
    pub fn update(&self, service: Service) -> AutoLogin {
        self.ivars().service.replace(service).auto_login
    }

    /// L'identifiant a changé dans le trousseau : il sera relu au prochain remplissage.
    pub fn forget_credential(&self) {
        *self.ivars().credential.borrow_mut() = None;
        *self.ivars().guard.borrow_mut() = AutoSubmitGuard::default();
    }

    pub fn set_main(&self, view: &WKWebView) {
        self.ivars().main.set(view as *const _);
    }

    pub fn home(&self) -> Option<String> {
        self.ivars().service.borrow().url.clone()
    }

    pub fn has_loaded(&self) -> bool {
        self.ivars().loaded.get()
    }

    pub fn is_downloading(&self) -> bool {
        self.ivars().downloads.get() > 0
    }

    /// La page est fermée.
    pub fn retire(&self) {
        self.ivars().main.set(null());
    }

    /// Un téléchargement ou une fenêtre ouverte dépend encore de la page.
    pub fn is_busy(&self) -> bool {
        self.is_downloading() || self.ivars().popups.borrow().iter().any(|p| !p.closed)
    }

    fn is_main(&self, view: &WKWebView) -> bool {
        std::ptr::eq(self.ivars().main.get(), view)
    }

    fn is_service_host(&self, host: &str) -> bool {
        self.ivars()
            .service
            .borrow()
            .host
            .as_deref()
            .is_some_and(|h| h.eq_ignore_ascii_case(host))
    }

    fn report(&self, loading: bool, error: Option<PageError>) {
        let state = PageState {
            id: self.ivars().service.borrow().id.clone(),
            loading,
            error,
        };
        let _ = self.ivars().app.emit("page", state);
    }

    /// Répond à WebKit une fois le certificat vérifié. `false` : la vérification n'a pas pu commencer, rien n'est répondu.
    fn check_certificate(&self, trust: *const SecTrust, address: String, handler: &TrustHandler) -> bool {
        let (this, handler) = (self.retain(), handler.copy());
        let answer = move |trust: &security_framework::trust::SecTrust, valid: bool, current: Option<String>| {
            // Reconnu par macOS (Let's Encrypt…) : traitement ordinaire, sans rien retenir.
            let accepted = !valid
                && current
                    .as_deref()
                    .is_some_and(|current| this.accepts_certificate(&address, current));
            if !accepted {
                handler.call((NSURLSessionAuthChallengeDisposition::PerformDefaultHandling, null_mut()));
                return;
            }
            let trust: *const SecTrust = trust.as_concrete_TypeRef().cast_const().cast();
            let credential: Retained<NSURLCredential> =
                unsafe { msg_send![NSURLCredential::class(), credentialForTrust: trust] };
            handler.call((
                NSURLSessionAuthChallengeDisposition::UseCredential,
                Retained::as_ptr(&credential) as *mut _,
            ));
        };
        unsafe { certificates::evaluate(trust.cast(), answer) }
    }

    /// Le premier certificat d'une adresse est retenu ; ensuite, lui seul est accepté.
    fn accepts_certificate(&self, address: &str, current: &str) -> bool {
        // Page fermée pendant la vérification (service modifié ou supprimé) : ne rien retenir pour elle.
        if self.ivars().main.get().is_null() {
            return false;
        }
        let app = &self.ivars().app;
        let id = self.ivars().service.borrow().id.clone();
        match certificates::check(app, &id, address, current) {
            CertificateCheck::Known => true,
            CertificateCheck::New => {
                if let Err(error) = certificates::remember(app, &id, address, current) {
                    let _ = app.emit("problem", error);
                }
                true
            }
            CertificateCheck::Changed(known) => {
                *self.ivars().changed.borrow_mut() = Some(CertificateChange {
                    address: address.into(),
                    known,
                    current: current.into(),
                });
                self.report(false, self.change_error());
                false
            }
        }
    }

    fn change_error(&self) -> Option<PageError> {
        let change = self.ivars().changed.borrow().clone()?;
        Some(PageError {
            message: tr("Le certificat de ce service a changé."),
            code: None,
            certificate: true,
            change: Some(change),
        })
    }

    /// La page a planté : on la recharge, sauf si elle replante sans arrêt.
    fn crashed(&self, view: &WKWebView) {
        let main = self.is_main(view);
        let guard = if main {
            &self.ivars().crashes
        } else {
            &self.ivars().popup_crashes
        };
        if guard.borrow_mut().allow_reload(Instant::now()) {
            unsafe { view.reload() };
        } else if main {
            self.report(
                false,
                Some(PageError {
                    message: tr("La page a planté plusieurs fois de suite."),
                    code: None,
                    certificate: false,
                    change: None,
                }),
            );
        } else {
            let text = tr("Une fenêtre de {name} a planté plusieurs fois de suite.");
            let text = text.replace("{name}", &self.ivars().service.borrow().name);
            let _ = self.ivars().app.emit("problem", text);
        }
    }

    fn failed(&self, view: &WKWebView, error: &NSError) {
        let (domain, code) = (error.domain().to_string(), error.code());
        if !self.is_main(view) || is_benign_error(&domain, code) {
            return;
        }
        if is_certificate_error(code) {
            if let Some(change) = self.change_error() {
                return self.report(false, Some(change));
            }
        }
        self.report(
            false,
            Some(PageError {
                message: error.localizedDescription().to_string(),
                code: Some(code),
                certificate: is_certificate_error(code),
                change: None,
            }),
        );
    }

    /// Un lien vers un autre site part dans le navigateur par défaut ; le reste ouvre une fenêtre.
    fn popup_for(
        &self,
        configuration: &WKWebViewConfiguration,
        action: &WKNavigationAction,
        features: &WKWindowFeatures,
    ) -> Option<Retained<WKWebView>> {
        if unsafe { action.navigationType() } == WKNavigationType::LinkActivated {
            if let Some(url) = unsafe { action.request() }.URL() {
                // Sans hôte (`blob:`, `about:`), le document vient de la page : le navigateur ne pourrait pas l'ouvrir.
                let elsewhere = url.host().is_some_and(|h| !self.is_service_host(&h.to_string()));
                if elsewhere {
                    NSWorkspace::sharedWorkspace().openURL(&url);
                    return None;
                }
            }
        }
        Some(self.open_popup(configuration, features))
    }

    fn open_popup(&self, configuration: &WKWebViewConfiguration, features: &WKWindowFeatures) -> Retained<WKWebView> {
        let mtm = self.mtm();
        let width = unsafe { features.width() }
            .map_or(1024.0, |n| n.doubleValue())
            .max(320.0);
        let height = unsafe { features.height() }
            .map_or(720.0, |n| n.doubleValue())
            .max(240.0);
        let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, height));

        // La configuration fournie par WebKit s'utilise telle quelle : elle relie la fenêtre à sa page.
        let view = unsafe { WKWebView::initWithFrame_configuration(WKWebView::alloc(mtm), rect, configuration) };
        let style = NSWindowStyleMask::Titled
            | NSWindowStyleMask::Closable
            | NSWindowStyleMask::Miniaturizable
            | NSWindowStyleMask::Resizable;
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                rect,
                style,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        unsafe {
            window.setReleasedWhenClosed(false);
            view.setNavigationDelegate(Some(ProtocolObject::from_ref(self)));
            view.setUIDelegate(Some(ProtocolObject::from_ref(self)));
            view.setInspectable(true);
        }
        window.setDelegate(Some(ProtocolObject::from_ref(self)));
        window.setTitle(&NSString::from_str(&self.ivars().service.borrow().name));
        window.setContentView(Some(&view));
        window.center();
        window.makeKeyAndOrderFront(None);

        let mut popups = self.ivars().popups.borrow_mut();
        popups.retain(|p| !p.closed);
        popups.push(Popup {
            window,
            view: view.clone(),
            closed: false,
        });
        view
    }

    /// Réponse au script de remplissage. Rien pour un cadre d'une autre adresse (protocole, hôte et port) que celle du
    /// service : un autre service de la même machine ne doit pas recevoir ses identifiants.
    fn autofill_reply(&self, message: &WKScriptMessage) -> Option<Retained<NSDictionary<NSString, AnyObject>>> {
        let origin = unsafe { message.frameInfo().securityOrigin() };
        let (scheme, host, port) = unsafe { (origin.protocol(), origin.host(), origin.port()) };
        let service = self.ivars().service.borrow().clone();
        if !service.is_origin(&scheme.to_string(), &host.to_string(), port) {
            return None;
        }
        let body = unsafe { message.body() }.downcast::<NSDictionary>().ok()?;
        let get = |key: &str| body.objectForKey(NSString::from_str(key).as_ref());
        let kind = get("kind")?.downcast::<NSString>().ok()?.to_string();
        let force = get("force")
            .and_then(|v| v.downcast::<NSNumber>().ok())
            .is_some_and(|n| n.boolValue());
        let mode = service.auto_login;

        match kind.as_str() {
            "config" => Some(dictionary(vec![("enabled", boolean(mode != AutoLogin::Off))])),
            "credentials" => {
                if !force && mode == AutoLogin::Off {
                    return None;
                }
                // Le trousseau n'est lu qu'au moment où un formulaire de connexion apparaît.
                let cached = self.ivars().credential.borrow().clone();
                let (user, password) = match cached {
                    Some(credential) => credential,
                    None => {
                        let credential = keychain::read(&service.id)?;
                        *self.ivars().credential.borrow_mut() = Some(credential.clone());
                        credential
                    }
                };
                let submit =
                    !force && mode == AutoLogin::FillAndSubmit && self.ivars().guard.borrow_mut().allow(Instant::now());
                Some(dictionary(vec![
                    ("username", string(&user)),
                    ("password", string(&password)),
                    ("submit", boolean(submit)),
                ]))
            }
            _ => None,
        }
    }
}
