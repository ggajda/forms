use topcoat::{
    Result,
    context::Cx,
    view::{View, attributes, component, view},
};

use crate::components::{
    field::{field, field_description, field_error, field_group, field_label},
    input::input,
};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputType {
    #[default]
    Text,
    Email,
    Number,
}

impl InputType {
    fn value(&self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Email => "mail",
            Self::Number => "number",
        }
    }
}

#[component]
pub async fn field_cs(
    cx: &Cx,
    id: &'static str,
    label: &'static str,
    #[default] input_type: InputType,
    #[default] description: &'static str,
    #[default] pattern: &'static str,
    #[default] error_msg: &'static str,
) -> Result<impl View> {
    let id_error = format!("{}_error", id);

    Ok(view! {
        field_group(
            field(
                attrs: attributes! { x-data="{valid: true}" },
                field_label(attrs: attributes! { for=(id) }, (format!("{}:", label)))
                input(
                    attrs: attributes! {
                        id=(id)
                        name=(id)
                        type=(input_type.value())
                        pattern=(pattern)
                        x-on:input=(format!(
                            "valid = validate('{}', $el.pattern, $el.value, '{}')",
                            id_error,
                            error_msg,
                        ))
                    }
                )
                if !description.is_empty() {
                    field_description(
                        attrs: attributes! { class="text-xs" },
                        (description)
                    )
                }
                field_error(
                    attrs: attributes! {
                        id=(id_error)
                        x-show="!valid"
                        x-transition=""
                        class="text-red-600 text-xs"
                    }
                )
            )
        )
    })
}
