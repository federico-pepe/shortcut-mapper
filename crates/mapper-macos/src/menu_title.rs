//! Coloured text for a line of our own menu.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSColor, NSFont, NSFontAttributeName, NSForegroundColorAttributeName};
use objc2_foundation::{NSAttributedString, NSDictionary, NSString};

/// `text` in the system's orange (macOS adjusts it for light and dark menus) and the normal menu font. Without the
/// font, a styled title falls back to another one.
pub fn orange(text: &str) -> Retained<NSAttributedString> {
    let color = NSColor::systemOrangeColor();
    let font = NSFont::menuFontOfSize(0.0);
    let values: [&AnyObject; 2] = [color.as_ref(), font.as_ref()];
    // SAFETY: both names are constants of AppKit, and each value has the type that its name asks for.
    unsafe {
        let attributes = NSDictionary::from_slices(&[NSForegroundColorAttributeName, NSFontAttributeName], &values);
        NSAttributedString::new_with_attributes(&NSString::from_str(text), &attributes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_is_orange_in_the_menu_font() {
        let title = orange("Update available: v9");
        assert_eq!(title.string().to_string(), "Update available: v9");
        let value = |name| unsafe { title.attribute_atIndex_effectiveRange(name, 0, std::ptr::null_mut()) }.expect("the attribute is set");
        let color = value(unsafe { NSForegroundColorAttributeName }).downcast::<NSColor>().unwrap();
        assert_eq!(color, NSColor::systemOrangeColor());
        let font = value(unsafe { NSFontAttributeName }).downcast::<NSFont>().unwrap();
        assert_eq!(font, NSFont::menuFontOfSize(0.0));
    }
}
