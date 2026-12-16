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

            <form x-data="{ invalid_field: false }" @submit.prevent="submit()">
                // x-data=r"{
                //     firstname: '',
                //     lastname: '',
                //     zip: '',
                //     email: '',
                //     errors: {},

                //     validate() {
                //         this.errors = {};

                //         if (this.firstname.trim().length < 3)
                //             this.errors.name = 'Imię musi mieć minimum 3 znaki';

                //         if (this.lastname.trim().length < 3)
                //             this.errors.surname = 'Nazwisko musi mieć minimum 3 znaki';

                //         if (!/^\d{5}$/.test(this.zip))
                //             this.errors.nip = 'NIP musi zawierać 10 cyfr';

                //         if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(this.email))
                //             this.errors.email = 'Niepoprawny adres e-mail';

                //         return Object.keys(this.errors).length === 0;
                //     }
                //     submit() {
                //         if (!this.validate()) return;

                //         alert('Formularz poprawny!');
                //     }
                // }"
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
                        attrs: attributes! { id="submit_btn" type="submit" disabled="" },
                        "Submit"
                    )
                )
            </form>
        )
    })
}
