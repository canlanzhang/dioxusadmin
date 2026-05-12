use crate::Route;
use crate::backend::Dog;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use crate::TitleState;

use crate::{
    backend::{save_dog,list_dogs},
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
pub fn NavBar() -> Element {
    rsx! {
        div {id:"title",
            Link{to:Route::DogView,
                h1 { "🌭 HotDog! " }
        }
        Link {to: Route::Favorites,id: "heart","♥️"}
     }
     Outlet::<Route> {}
    }
}

#[component]
pub fn Favorites() -> Element {
    let Favorites_resource = use_server_future(list_dogs)?;

    let favorites = Favorites_resource.read();

    match favorites.as_ref() {
        None => return rsx! { "加载中..." },
        Some(Ok(list))=>{
            return rsx! {
                div { id:"favorites",
                    div{ id: "Favorites_container",
                        for l in list {
                            div {  
                                key:"{l.id}",
                                class:"favorite-dog",
                                img {src:"{l.url}"  }
                            }
                        }
                    }
                }   
           }
        },
        Some(Err(_)) =>{
            return rsx!{"加载失败"}
        },
     

    };

  
}


#[component]
pub fn DogView() -> Element {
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
