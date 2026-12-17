function validate(name, pattern, value, error_msg) {
    const valid = !pattern || new RegExp(pattern).test(value);
    document.getElementById(name).textContent = valid ? "" : error_msg;
    return valid;
}

function validateForm() {
    return true;
};

function formEvent() {
    document.addEventListener("htmx:confirm", function (event) {
        if (!validateForm()) {
            event.preventDefault();
            return;
        }

        event.preventDefault();
        event.detail.issueRequest(true);
    });
}

formEvent()