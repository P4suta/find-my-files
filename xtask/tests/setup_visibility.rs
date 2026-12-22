use std::fs;
use std::path::Path;

#[test]
fn setup_explains_filename_visibility_before_enabling_search() {
    let app = Path::new(env!("CARGO_MANIFEST_DIR")).join("../app/FindMyFiles");
    let page = fs::read_to_string(app.join("MainPage.xaml")).expect("main page");
    let (_, setup) = page.split_once(r#"x:Name="SetupArea""#).expect("setup");
    let (intro, _) = setup.split_once(r#"x:Uid="EnableSearch""#).expect("button");
    assert!(intro.contains(r#"x:Uid="SetupBody""#));

    for (locale, notice) in [
        (
            "en-US",
            "names and paths of files you don't have permission to open",
        ),
        ("ja-JP", "開く権限のないファイルの名前やパス"),
        ("zh-Hans", "无权打开的文件的名称和路径"),
    ] {
        let path = app.join("Strings").join(locale).join("Resources.resw");
        let resources = fs::read_to_string(path).expect("localized resources");
        let (_, entry) = resources
            .split_once(r#"name="SetupBody.Text""#)
            .expect("setup text");
        let (body, _) = entry.split_once("</data>").expect("end of setup text");
        assert!(body.contains(notice));
    }
}
