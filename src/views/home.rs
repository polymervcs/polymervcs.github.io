use dioxus::prelude::*;

use crate::components::IconSvg;
use crate::icons;
use crate::Route;

#[component]
pub fn Home() -> Element {
    rsx! {
        document::Title { "PolymerVCS" }
        section { class: "hero flex-1 py-24",
            div { class: "hero-content text-center",
                div { class: "max-w-md",
                    h1 { class: "text-5xl font-bold", "PolymerVCS" }
                    p { class: "py-6 text-lg text-base-content/70",
                        "A Version Control System for game development, and projects with text and large binary files."
                    }
                    div { class: "flex flex-wrap justify-center gap-2 sm:gap-3",
                        Link { class: "btn btn-primary", to: Route::Downloads {}, "Download" }
                        // The docs are the mdBook in book/, not a route, so this is a plain link that loads them.
                        a { class: "btn", href: "/docs/", "Documentation" }
                        a {
                            class: "btn btn-square",
                            href: "https://github.com/polymervcs/polymervcs",
                            title: "PolymerVCS on GitHub",
                            "aria-label": "PolymerVCS on GitHub",
                            IconSvg { icon: &icons::GITHUB, class: "size-5" }
                        }
                        a {
                            class: "btn btn-square",
                            href: "https://bsky.app/profile/polymervcs.com",
                            title: "PolymerVCS on Bluesky",
                            "aria-label": "PolymerVCS on Bluesky",
                            IconSvg { icon: &icons::BLUESKY, class: "size-5" }
                        }
                    }
                }
            }
        }
    }
}
