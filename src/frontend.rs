use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use crate::TitleState;

use crate::{
    backend::{save_dog},
};

//use anyhow::Result;


#[derive(serde::Deserialize)]
struct DogApi {
    message: String,
}


// Create a new wrapper type


#[component]
pub fn Home() -> Element {
    
    rsx! {
        Title {  }
        DogView {  }
    }
}


#[component]
fn Title() -> Element {
    
    let title = use_context::<TitleState>();
    rsx! {
        h1 { "{title.0}" }
    }
}


#[component]
fn DogView() -> Element {
    let mut img_src = use_resource(|| async move {
         reqwest::get( "https://dog.ceo/api/breeds/image/random" )
             . await
             .unwrap()
             .json::<DogApi>()
             . await
             .unwrap()
             .message
     });

    rsx! {
        div { id: "dogview",
            img { src: img_src.cloned().unwrap_or_default() }
        }
        div { id: "buttons",
            button { onclick: move | _ | img_src.restart(), id: "skip" , "skip" }
            button {
                id: "save",
                onclick: move |_| async move {
                    let current = img_src.cloned().unwrap();
                    img_src.restart();
                    _ = save_dog(current).await;
                },

                "save!"
            }
        }
    }
}
