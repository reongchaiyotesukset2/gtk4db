use std::{
    string::ToString,
    time::{SystemTime, UNIX_EPOCH},
};
use diesel::prelude::*;
use gtk::{
    gdk_pixbuf, gio,
    glib::{self, clone},
    prelude::*,
    subclass::prelude::*,
};
use crate::{
    schema::providers,
};

pub struct ProviderPatch {
    pub name: String,
    pub website: Option<String>,
    pub help_url: Option<String>,
    pub image_uri: Option<String>,
    pub period: i32,
    pub digits: i32,
    pub default_counter: i32,
    pub algorithm: String,
    pub method: String,
    pub is_backup_restore: bool,
}



#[derive(Identifiable, Queryable)]
#[diesel(table_name = providers)]
pub struct DieselProvider {
    pub id: i32,
    
}

mod imp {
    use std::cell::{Cell, RefCell};

    use super::*;

    #[derive(glib::Properties)]
    #[properties(wrapper_type = super::Provider)]
    pub struct Provider {
        #[property(get, set, construct_only)]
        pub id: Cell<u32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Provider {
        const NAME: &'static str = "Provider";
        type Type = super::Provider;

        fn new() -> Self {
            
            Self {
                id: Cell::default(),
                
            }
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for Provider {
        fn dispose(&self) {
            
            }
        
    }

    impl Provider {

        
    }
}


glib::wrapper! {
    pub struct Provider(ObjectSubclass<imp::Provider>);
}

impl Provider {


    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: u32,
  
    ) -> Provider {
        glib::Object::builder()
            .property("id", id)
            
            .build()
    }


}
//______
/*
impl From<DieselProvider> for Provider {
    fn from(p: DieselProvider) -> Self {
        Self::new(
            p.id as u32,
            &p.name,
            p.period as u32,
            p.method.parse::<Method>().unwrap(),
            p.algorithm.parse::<Algorithm>().unwrap(),
            p.digits as u32,
            p.default_counter as u32,
            p.website,
            p.help_url,
            p.image_uri,
        )
    }
}

impl From<&Provider> for DieselProvider {
    fn from(p: &Provider) -> Self {
        Self {
            id: p.id() as i32,
            name: p.name(),
            period: p.period() as i32,
            method: p.method().to_string(),
            algorithm: p.algorithm().to_string(),
            digits: p.digits() as i32,
            default_counter: p.default_counter() as i32,
            website: p.website(),
            help_url: p.help_url(),
            image_uri: p.image_uri(),
        }
    }
}
*/