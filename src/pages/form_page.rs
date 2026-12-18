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
                //id="result"
                id="mainForm"
                novalidate=""
                hx-post="/api/form"
                hx-target="#result"
                hx-on:htmx:before-request="if (!validateForm()) event.preventDefault()"
                hx-on:htmx:after-request="if (event.detail.successful) this.reset()"
            >
                card_content(
                    field_set(
                        field_legend("Person data")
                        field_cs(
                            id: "firstname",
                            label: "First name",
                            //pattern: r#"^[a-zA-ZąćęłńóśźżĄĆĘŁŃÓŚŹŻ0-9 ."-]{3,}$"#,
                            pattern: r#"^[a-zA-ZąćęłńóśźżĄĆĘŁŃÓŚŹŻ]{3,}$"#,
                            error_msg: "Fill in correct data!"
                        )
                        field_cs(
                            id: "lastname",
                            label: "Last name",
                            pattern: r#"^[a-zA-ZąćęłńóśźżĄĆĘŁŃÓŚŹŻ]{3,}$"#,
                            error_msg: "Fill in correct data!"
                        )
                        field_cs(
                            id: "zip",
                            label: "Post code",
                            pattern: r"^[0-9]{2}-[0-9]{3}$",
                            error_msg: "Wrong zip code format!"
                        )
                        field_cs(
                            id: "email",
                            label: "E-mail",
                            pattern: r"^[a-zA-Z0-9._%+\-]+@[a-zA-Z0-9.\-]+\.[a-zA-Z]{2,}$",
                            error_msg: "Wrong e-mail format!",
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
