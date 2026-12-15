use omwebview::{parse, render, Error, Profile, MAX_INPUT, om_render_v1, om_abi_version};

#[test] fn nested_dom() { assert_eq!(parse("<div><p>hello</p></div>", 10).unwrap().len(), 1); }
#[test] fn rejects_unbalanced() { assert_eq!(parse("<p>x</div>", 10), Err(Error::Syntax)); }
#[test] fn rejects_script() { assert_eq!(parse("<script>x</script>", 10), Err(Error::Unsupported)); }
#[test] fn rejects_event_attribute() { assert_eq!(parse("<p onclick=\"x\">x</p>", 10), Err(Error::Unsupported)); }
#[test] fn rejects_network_resource() { assert!(parse("<img src=\"https://example.com\">", 10).is_err()); }
#[test] fn unicode_supported() { assert_eq!(parse("é", 10), Ok(vec![omwebview::Node::Text("é".into())])); }
#[test] fn input_bound() { assert_eq!(parse(&"a".repeat(MAX_INPUT+1), 10), Err(Error::Limit)); }
#[test] fn depth_bound() { assert_eq!(parse(&"<div>".repeat(40), 100), Err(Error::Limit)); }
#[test] fn node_bound() { assert_eq!(parse("<p>x</p>", 1), Err(Error::Limit)); }
#[test] fn paint_and_css() {
    let out = render("<p style=\"color:#12abcd;font-size:20px\">hi</p>", 360, Profile::Balanced).unwrap();
    assert_eq!(out, "OMDL1\t2\nT\t12\t36\t20\t12abcd\thi\n");
}
#[test] fn width_bound() { assert_eq!(render("a", 0, Profile::Balanced), Err(Error::Width)); }
#[test] fn profile_bounds() {
    assert_eq!(Profile::Nano.node_limit(), 128);
    assert_eq!(Profile::try_from(6), Err(Error::Profile));
    for n in 0..6 { assert!(Profile::try_from(n).is_ok()); }
}
#[test] fn wraps_text() {
    let out = render("abcdefghijklmnop", 64, Profile::Nano).unwrap();
    assert!(out.lines().count() > 2);
}
#[test] fn ffi_roundtrip() {
    let input = b"<p>hello</p>";
    let mut out = [0u8; 1024];
    let len = unsafe { om_render_v1(input.as_ptr(), input.len(), 360, 2, out.as_mut_ptr(), out.len()) };
    assert!(len > 0);
    assert!(std::str::from_utf8(&out[..len as usize]).unwrap().contains("hello"));
    assert_eq!(om_abi_version(), 1);
    assert_eq!(unsafe { om_render_v1(input.as_ptr(), input.len(), 360, 2, out.as_mut_ptr(), 1) }, -2);
}
