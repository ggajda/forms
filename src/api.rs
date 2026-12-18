use topcoat::{
    Result,
    context::Cx,
    router::{content::Form, route},
    view::{ViewExt, ViewHandle, view},
};

use serde::Deserialize;

#[derive(Deserialize)]
struct FormData {
    firstname: String,
    lastname: String,
    zip: String,
    email: String,
}

#[route(POST "/api/form")]
pub async fn create(cx: &Cx, Form(form): Form<FormData>) -> Result<ViewHandle> {
    let firstname = form.firstname.trim();
    if !firstname.is_empty() {
        println!("{}", firstname);
    }
    Ok(view! { <p>(firstname)</p> }.single().await?)
}
