import { renderThemeSpecimen } from "./theme-specimen";

const app = document.querySelector<HTMLDivElement>("#app");
if (!app) throw new Error("theme-specimen.html is missing #app");
void renderThemeSpecimen(app);
