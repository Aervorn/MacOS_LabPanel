//! Icônes qui ne viennent pas de Dashboard Icons : symboles SF et images choisies sur le Mac.

use super::{dialogs, png_data_url};
use base64::Engine;
use labpanel_core::{tr, write_atomically};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSBitmapImageFileType, NSBitmapImageRep, NSCompositingOperation, NSDeviceRGBColorSpace, NSGraphicsContext, NSImage,
    NSImageInterpolation, NSImageSymbolConfiguration,
};
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString, NSUUID};
use std::path::Path;

/// Côté des images importées, comme la version Swift.
const SIDE: f64 = 256.0;

/// Le symbole SF en noir sur transparent : l'habillage s'en sert de masque pour le colorer.
pub fn symbol(name: &str) -> Option<String> {
    let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None)?;
    let configuration = NSImageSymbolConfiguration::configurationWithPointSize_weight(96.0, 0.0);
    let image = image.imageWithSymbolConfiguration(&configuration)?;
    png_data_url(&image)
}

/// Image importée (`Icons/custom/…`), en `data:`.
pub fn file(folder: &Path, name: &str) -> Option<String> {
    // Un simple nom de fichier : pas de chemin.
    if Path::new(name).file_name()?.to_str()? != name {
        return None;
    }
    let data = std::fs::read(folder.join(name)).ok()?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(data);
    Some(format!("data:image/png;base64,{encoded}"))
}

/// Fait choisir une image, la copie réduite dans `folder` et rend son nom. `None` : annulé.
pub fn choose(folder: &Path) -> Result<Option<String>, String> {
    let mtm = MainThreadMarker::new().expect("AppKit s'utilise sur le fil principal");
    let Some(url) = dialogs::choose_files(false, false, mtm).and_then(|urls| urls.firstObject()) else {
        return Ok(None);
    };
    let unreadable = || tr("Cette image ne peut pas être lue.");
    let image = NSImage::initWithContentsOfURL(NSImage::alloc(), &url).ok_or_else(unreadable)?;
    let png = square_png(&image).ok_or_else(unreadable)?;
    let name = format!("{}.png", NSUUID::UUID().UUIDString());
    write_atomically(&folder.join(&name), &png)
        .map_err(|e| tr("Enregistrement impossible : {error}").replace("{error}", &e.to_string()))?;
    Ok(Some(name))
}

/// L'image centrée dans un carré transparent, en PNG.
fn square_png(image: &NSImage) -> Option<Vec<u8>> {
    let size = image.size();
    if size.width <= 0.0 || size.height <= 0.0 {
        return None;
    }
    let bitmap: Retained<NSBitmapImageRep> = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            SIDE as isize,
            SIDE as isize,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )
    }?;
    let scale = (SIDE / size.width).min(SIDE / size.height);
    let drawn = NSSize::new(size.width * scale, size.height * scale);
    let target = NSRect::new(
        NSPoint::new((SIDE - drawn.width) / 2.0, (SIDE - drawn.height) / 2.0),
        drawn,
    );
    let whole = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(0.0, 0.0));
    let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&bitmap)?;
    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&context));
    context.setImageInterpolation(NSImageInterpolation::High);
    image.drawInRect_fromRect_operation_fraction(target, whole, NSCompositingOperation::SourceOver, 1.0);
    context.flushGraphics();
    NSGraphicsContext::restoreGraphicsState_class();

    let properties = NSDictionary::<NSString, AnyObject>::new();
    let png = unsafe { bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &properties) }?;
    Some(png.to_vec())
}
