use gtk::{gio, glib};
mod config;
mod application;
mod widgets;

use application::Application;
fn main()->glib::ExitCode {  
  
  gtk::init().expect("failed to init gtk");
   
   let res = gio::Resource::load("data/resources.gresource")
        .expect("Could not load resources");
    /*let res = gio::Resource::load(config::PKGDATADIR.to_owned() + "/resources.gresource")
        .expect("Could not load resources");*/
    gio::resources_register(&res);

    glib::set_application_name("gtk4");

    Application::run()
    
}



