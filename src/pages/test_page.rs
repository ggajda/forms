use topcoat::{
    Result,
    context::Cx,
    router::page,
    view::{View, attributes, view},
};

use crate::components::{button::button, card::card};

#[page("/test")]
pub async fn test_page(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div x-data="{ result: 0 }">
            card(
                attrs: attributes! { class="grid grid-rows p-10" },
                <span class="text-xl font-bold">"Test page"</span>
                button(
                    attrs: attributes! { x-on:click="result++" class="w-xs" },
                    "add one"
                )
                <div>
                    "Wynik: "
                    <span x-text="result"></span>
                </div>
            )
        </div>
    })
}
