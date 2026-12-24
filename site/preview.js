// The radio switch works without scripts. Only intervene if a preview fails.
const proof = document.querySelector('.proof');
const images = [...proof.querySelectorAll('.plate img')];
const views = [...proof.querySelectorAll('input')];
const error = proof.querySelector('.preview-error');
const retry = error.querySelector('button');
const statusText = error.querySelector('[role="status"]');

function updatePreview() {
  const failed = views.filter(view => view.disabled);
  const available = views.find(view => !view.disabled);
  proof.querySelector('.plate').hidden = !available;
  if (available && !views.some(view => view.checked)) available.checked = true;
  if (!failed.length && document.activeElement === retry) {
    views.find(view => view.checked).focus();
  }
  error.hidden = !failed.length;
  statusText.textContent = !available ? 'Neither preview loaded.'
    : failed.length ? `Can’t load ${failed[0].labels[0].textContent}.` : '';
}

images.forEach((image, index) => {
  const view = views[index];
  function failed() {
    const focused = view === document.activeElement;
    image.hidden = true;
    view.checked = false;
    view.disabled = true;
    updatePreview();
    if (focused) (views.find(other => other.checked) || retry).focus();
  }
  image.addEventListener('error', failed);
  image.addEventListener('load', () => {
    if (view.disabled) {
      image.hidden = false;
      view.disabled = false;
      updatePreview();
    }
  });
  if (image.complete && !image.naturalWidth) failed();
});

retry.addEventListener('click', () => {
  statusText.textContent = 'Retrying…';
  images.forEach((image, index) => {
    if (views[index].disabled) image.src = image.src;
  });
});
