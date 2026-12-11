use gtk::{gio, glib};
/*
mod utils;
use gettextrs::*;
mod application;
mod backup;
mod config;
mod models;
mod schema;
mod widgets;

use application::Application;
*/
mod config;

fn main() -> glib::ExitCode {
   // tracing_subscriber::fmt::init();
    gtk::init().expect("failed to init gtk");
    //aperture::init(config::APP_ID);


    let res = gio::Resource::load(config::PKGDATADIR.to_owned() + "/authenticator.gresource")
        .expect("Could not load resources");
    gio::resources_register(&res);

    glib::set_application_name("gtk4");

    Application::run()
}



