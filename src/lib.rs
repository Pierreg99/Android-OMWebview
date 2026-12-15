//! OMWebView experimental offline rendering core, not a standards-compliant browser.
mod html;
mod css;
pub use css::{query, Selector, parse_stylesheet, Rule};
pub use html::Style;
mod layout;
pub use html::{parse, Node};
pub use layout::{display_list, Profile};
pub const MAX_INPUT: usize = 16_384;
pub const MAX_OUTPUT: usize = 262_144;
pub const ABI_VERSION: u32 = 1;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Input, Syntax, Unsupported, Limit, Width, Profile,
}

pub fn render(html: &str, width: u32, profile: Profile) -> Result<String, Error> {
    render_with_css(html, "", width, profile)
}

/// Host-only stylesheet API; C ABI v1 remains unchanged.
pub fn render_with_css(html: &str, css: &str, width: u32, profile: Profile) -> Result<String, Error> {
    if !(64..=4096).contains(&width) {
        return Err(Error::Width);
    }
    let mut dom = parse(html, profile.node_limit())?;
    let rules = css::parse_stylesheet(css)?;
    css::apply(&mut dom, &rules);
    layout::display_list(&dom, width, profile)
}

#[no_mangle]
pub extern "C" fn om_abi_version() -> u32 { ABI_VERSION }

/// Returns byte length, or -1 on invalid input, -2 on insufficient capacity.
/// # Safety
/// input must be readable for len bytes; output writable for cap bytes;
/// the ranges must not overlap. Both pointers must remain valid during this call.
#[no_mangle]
pub unsafe extern "C" fn om_render_v1(
    input: *const u8, len: usize, width: u32, profile: u32,
    output: *mut u8, cap: usize,
) -> isize {
    if input.is_null() || output.is_null() || len > MAX_INPUT || cap > MAX_OUTPUT {
        return -1;
    }
    let bytes = unsafe { std::slice::from_raw_parts(input, len) };
    let Ok(source) = std::str::from_utf8(bytes) else { return -1 };
    let Ok(mode) = Profile::try_from(profile) else { return -1 };
    let Ok(result) = render(source, width, mode) else { return -1 };
    if result.len() > cap { return -2; }
    unsafe { std::ptr::copy_nonoverlapping(result.as_ptr(), output, result.len()); }
    result.len() as isize
}
