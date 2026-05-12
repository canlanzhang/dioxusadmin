mod backend;
mod frontend;

use frontend::*;
use dioxus::prelude::*;

static ICON: Asset = asset!("/assets/favicon.ico");
static CSS: Asset = asset!("/assets/main.css");
const HEADER_SVG: Asset = asset!("/assets/header.svg");

#[derive(Routable, PartialEq, Clone)]
enum Route {
    #[layout(NavBar)]
    #[route("/")]
    DogView,

    #[route("/favorites")]
    Favorites,

    //#[route("/:..segments")]
    //PageNotFound {segments: Vec<String>},
}



#[derive(Clone)]
pub struct TitleState(pub String);

fn main() {
    dioxus::launch(App);
}

#[component]
 fn App() -> Element {
    // Provide that type as a Context
    use_context_provider(|| TitleState("DioxusAdmin".to_string()));
    rsx! {
        document::Stylesheet{href:CSS}
        Router::<Route> {}
    }
}




