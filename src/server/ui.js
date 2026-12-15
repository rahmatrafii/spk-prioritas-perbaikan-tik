// Keep the submitter's name and value in the POST, including the draft/final choice.
document.addEventListener('submit', (event) => {
    const form = event.target;
    if (event.defaultPrevented || form.method !== 'post') return;
    if (form.getAttribute('aria-busy') === 'true') {
        event.preventDefault();
        return;
    }
    form.setAttribute('aria-busy', 'true');
    const button = event.submitter;
    const original = button && [...button.childNodes];
    if (button) {
        button.setAttribute('aria-disabled', 'true');
        if (!button.hasAttribute('aria-label')) {
            button.textContent = form.classList.contains('sign-in')
                ? 'Masuk…'
                : form.getAttribute('action') === '/prediksi'
                  ? 'Memprediksi…'
                  : 'Menyimpan…';
        }
    }
    // The browser can restore the original DOM from its back/forward cache.
    window.addEventListener(
        'pagehide',
        () => {
            form.removeAttribute('aria-busy');
            if (button) {
                button.removeAttribute('aria-disabled');
                button.replaceChildren(...original);
            }
        },
        { once: true },
    );
});

// A mobile popover must leave the top layer when the permanent sidebar appears.
const sidebar = document.getElementById('sidebar');
if (sidebar?.hidePopover) {
    window.matchMedia('(min-width: 64rem)').addEventListener('change', (event) => {
        if (event.matches && sidebar.matches(':popover-open')) sidebar.hidePopover();
    });
}
