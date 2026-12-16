function validate(pattern, value) {
    //if (!pattern || !value) {
    if (!pattern) {
        return false;
    }

    return !new RegExp(pattern).test(value);
}