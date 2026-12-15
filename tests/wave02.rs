use omwebview::{parse, render, render_with_css, query, Selector, Node, Profile, Error, om_render_v1};
#[test] fn utf8_wrap() {
    let output=render("世界é🙂世界é🙂",64,Profile::Nano).unwrap();
    let text:String=output.lines().skip(1).map(|s|s.split('\t').nth(5).unwrap()).collect();
    assert_eq!(text,"世界é🙂世界é🙂");
}
#[test] fn entities_decode() {
    assert_eq!(parse("&lt;&amp;&#x1F600;&#233;",10).unwrap(),vec![Node::Text("<&😀é".into())]);
}
#[test] fn invalid_entity() {assert!(parse("&#xD800;",10).is_err());assert!(parse("&unknown;",10).is_err());}
#[test] fn control_rejected() {assert_eq!(parse("a\0",10),Err(Error::Input));assert_eq!(parse("&#0;",10),Err(Error::Input));}
#[test] fn comments_and_case() {assert_eq!(parse("<!-- ignored --><P>Hi</p>",10).unwrap(),parse("<p>Hi</p>",10).unwrap());}
#[test] fn unterminated_comment() {assert_eq!(parse("<!-- x",10),Err(Error::Syntax));}
#[test] fn quote_aware() {assert_eq!(parse("<p id='a>b'>x</p>",10),Err(Error::Syntax));}
#[test] fn duplicate_attr() {assert_eq!(parse("<p id='a' id='b'>x</p>",10),Err(Error::Syntax));}
#[test] fn query_dom() {
    let nodes=parse("<div id='root'><p class='a b'>x</p><p class='b'>y</p></div>",10).unwrap();
    assert_eq!(query(&nodes,&Selector::parse(".b").unwrap()).len(),2);
    assert_eq!(query(&nodes,&Selector::parse("#root").unwrap()).len(),1);
    assert_eq!(query(&nodes,&Selector::parse("P").unwrap()).len(),2);
}
#[test] fn specificity_and_order() {
    let out=render_with_css("<p class='a' id='x'>hello</p>","#x{color:#abcdef}.a{color:#111111;font-size:20px}.a{font-size:24px}p{color:#222222}",360,Profile::Balanced).unwrap();
    assert!(out.contains("\t24\tabcdef\thello"));
}
#[test] fn inline_overrides() {
    let out=render_with_css("<p id='x' style='color:#123456'>hello</p>","#x{color:#abcdef}",360,Profile::Balanced).unwrap();
    assert!(out.contains("\t123456\thello"));
}
#[test] fn inherited_color() {
    let out=render_with_css("<div class='a'><p>x</p></div>",".a{color:#102030}",360,Profile::Balanced).unwrap();
    assert!(out.contains("\t102030\tx"));
}
#[test] fn unsupported_css() {
    for css in ["p span{color:#123456}","@import 'x';","p{background:url(x)}","p{color:#123456"] {
        assert!(render_with_css("<p>x</p>",css,360,Profile::Balanced).is_err());
    }
}
#[test] fn css_bound() {assert_eq!(render_with_css("x",&"p{color:#123456}".repeat(65),360,Profile::Nano),Err(Error::Limit));}
#[test] fn escaped_markup_inert() {
    let out=render("&lt;script&gt;no&lt;/script&gt;",360,Profile::Balanced).unwrap();
    assert!(out.contains("<script>no</script>"));
}
#[test] fn ffi_utf8_and_bad_utf8() {
    let mut out=[0u8;1024];let src="你好".as_bytes();
    let n=unsafe{om_render_v1(src.as_ptr(),src.len(),360,2,out.as_mut_ptr(),out.len())};
    assert!(n>0);assert!(std::str::from_utf8(&out[..n as usize]).unwrap().contains("你好"));
    let bad=[0xffu8];assert_eq!(unsafe{om_render_v1(bad.as_ptr(),1,360,2,out.as_mut_ptr(),out.len())},-1);
}
