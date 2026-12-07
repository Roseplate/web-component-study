import init, { reverse } from "./wasm1/pkg/wasm1.js";

await init();

console.log(reverse("ok"));