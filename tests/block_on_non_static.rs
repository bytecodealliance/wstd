//! `block_on` must accept futures with non-`'static` outputs and borrowed
//! captures, on both WASIp2 and WASIp3.

#[test]
fn block_on_non_static_output() {
    let mut value = String::from("hello");
    let borrowed: &str = wstd::runtime::block_on(async {
        wstd::task::sleep(wstd::time::Duration::from_millis(1)).await;
        value.push_str(", world");
        value.as_str()
    });
    assert_eq!(borrowed, "hello, world");
}
