mod bridge;
mod lab;
mod player;
mod tiles;
mod tools;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QQuickStyle, QString, QUrl};

fn main() {
    // qml6glsink shares its textures through OpenGL, so Qt Quick must render with it too.
    // A session-wide QT_QUICK_BACKEND=software would override that and leave the video black.
    std::env::remove_var("QT_QUICK_BACKEND");
    std::env::set_var("QSG_RHI_BACKEND", "opengl");
    if let Err(e) = player::init() {
        eprintln!("{e}");
        std::process::exit(1);
    }

    QQuickStyle::set_style(&QString::from("Basic"));

    let mut app = QGuiApplication::new();
    if let Some(mut app_pin) = app.as_mut() {
        app_pin
            .as_mut()
            .set_application_name(&QString::from("iPhone Master"));
        app_pin
            .as_mut()
            .set_application_display_name(&QString::from("iPhone Master"));
        app_pin
            .as_mut()
            .set_organization_name(&QString::from("iPhoneMaster"));
        app_pin
            .as_mut()
            .set_application_version(&QString::from(env!("CARGO_PKG_VERSION")));
    }

    cxx_qt::init_qml_module!("com.iphonemaster.app");

    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine_pin) = engine.as_mut() {
        engine_pin.load(&QUrl::from("qrc:/qt/qml/com/iphonemaster/app/qml/Main.qml"));
    }

    if let Some(app_pin) = app.as_mut() {
        app_pin.exec();
    }
}
