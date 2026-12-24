use std::cell::OnceCell;
use adw::prelude::*;
use gtk::{
    gio,
    glib::{self},
    subclass::prelude::*,
};

use crate::{
    application::Application,
    models::{ProvidersModel},
};


mod imp {
    use adw::subclass::prelude::*;
    use glib::subclass;

    use super::*;

  #[derive(Default, gtk::CompositeTemplate, glib::Properties)]
    #[template(resource = "/com/example/gtk4db/window.ui")]
    
    #[properties(wrapper_type = super::Window)]
    pub struct Window {
      #[property(get, set, construct_only)]
        pub model: OnceCell<ProvidersModel>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Window {
        const NAME: &'static str = "Window";
        type Type = super::Window;
        type ParentType = adw::ApplicationWindow;
        type Interfaces = (gio::Initable,);

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
      
            
        }

        fn instance_init(obj: &subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for Window {
        fn constructed(&self) {
            self.parent_constructed();
            let _win = self.obj();
            
        }
    }
    impl WidgetImpl for Window {}
    impl WindowImpl for Window {}
    impl ApplicationWindowImpl for Window {}
    impl AdwApplicationWindowImpl for Window {}
    impl InitableImpl for Window {
        fn init(&self, _cancellable: Option<&gio::Cancellable>) -> Result<(), glib::Error> {
      
            
            Ok(())
        }
    }
}

glib::wrapper! {
    pub struct Window(ObjectSubclass<imp::Window>)
        @extends gtk::Widget, gtk::Window, gtk::ApplicationWindow, adw::ApplicationWindow,
        @implements gio::Initable, gio::ActionMap, gio::ActionGroup, gtk::Accessible,
                    gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager,
                    gtk::Native, gtk::Root;
}

impl Window {
  
    pub fn new(model: &ProvidersModel,app: &Application) -> Self {
        gio::Initable::builder()
            .property("application", app)
            .build(gio::Cancellable::NONE)
            .unwrap()
    }  

    fn app(&self) -> Application {
        self.application().and_downcast::<Application>().unwrap()
    }
    
}
