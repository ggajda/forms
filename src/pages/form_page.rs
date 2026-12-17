use topcoat::{
    Result,
    context::Cx,
    router::page,
    view::{View, attributes, view},
};

use crate::components::{
    button::button,
    card::{card, card_content, card_description, card_footer, card_header, card_title},
    field::{field_legend, field_set},
};

use crate::components_cs::field_cs::{InputType, field_cs};

#[page("/")]
pub async fn form(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        card(
            attrs: attributes! { class="mx-auto mt-15 w-sm md:w-md xl:w-2xl" },
            card_header(
                card_title("Form")
                card_description("Form playground")
            )

            <form
                id="mainForm"
                novalidate=""
                hx-post="/users/create"
                hx-target="#result"
                hx-on:htmx:before-request="if (!validateForm()) event.preventDefault()"
            >
                card_content(
                    field_set(
                        field_legend("Person data")
                        field_cs(
                            id: "firstname",
                            label: "First name",
                            pattern: "^[a-z]{3,}$",
                            error_msg: "Fill in correct data!"
                        )
                        field_cs(
                            id: "lastname",
                            label: "Last name",
                            pattern: "^[a-z]{3,}$",
                            error_msg: "Fill in correct data!"
                        )
                        field_cs(id: "zip", label: "Post code")
                        field_cs(
                            id: "email",
                            label: "E-mail",
                            input_type: InputType::Email
                        )
                    )
                )

                card_footer(
                    attrs: attributes! { class="flex justify-end" },
                    button(
                        attrs: attributes! { id="submit_btn" type="submit" },
                        "Submit"
                    )
                )
            </form>
            <div id="result"></div>
        )
    })
}
