const input = document.querySelector("#image-input");
const userButton = document.querySelector("#user-button");
const userImage = document.querySelector("#user-image");
const sepiaImage = document.querySelector("#sepia-image");

let file;

input.addEventListener('change', (event) => {
  file = event.target.files[0];
  if (file instanceof File) {
    const objectUrl = URL.createObjectURL(file);
    userImage.src = objectUrl;
    userImage.style.display = 'block';

    userImage.onload = () => {
      URL.revokeObjectURL(objectUrl);
    }
  }
})


userButton.addEventListener("click", async () => {
  if (!file) return;

  // dynamically get js bundle and wasm code
  const { transform, default: init } = await import("./pkg/wasm_sepia_image.js");

  init();

  const arrayBuffer = await file.arrayBuffer();
  const inputBytes = new Uint8Array(arrayBuffer);

  const sepiaBytes = transform(inputBytes);

  const blob = new Blob([sepiaBytes], { type: "image/bmp" });
  const sepiaUrl = URL.createObjectURL(blob);

  sepiaImage.src = sepiaUrl;
  sepiaImage.style.display = 'block';
  sepiaImage.onload = () => {
    URL.revokeObjectURL(sepiaUrl);
  };
});
