function validate(id) {
    const el = document.getElementById(id);
    const id_error = `${id}_error`;
    const error = document.getElementById(id_error);

    const valid = !el.pattern || new RegExp(el.pattern).test(el.value);

    // console.log("ID:", id);
    // console.log("Valid:", valid);
    // console.log("Title:", el.title);
    // console.log("Error element:", error);

    if (error) {
        error.textContent = valid ? "" : el.title;
    }

    return valid;
}
// function validate(id) {
//     const el = document.getElementById(id);
//     const id_error = `${id}_error`;

//     const valid = !el.pattern || new RegExp(el.pattern).test(el.value);
//     document.getElementById(id_error).textContent = valid ? "" : el.title;

//     return valid;
// }

function validateForm() {
    const inputs = document.querySelectorAll("#mainForm input");

    const validateArray = [];
    let valid = false;

    inputs.forEach(input => {
        valid = validate(input.id);
        validateArray.push(valid)
    });

    if (validateArray.some(value => value === false)) {
        return false;
    }

    return true;
};