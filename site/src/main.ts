import { mount } from "svelte";
import "@fontsource-variable/newsreader/opsz.css";
import "@fontsource-variable/newsreader/opsz-italic.css";
import "@fontsource-variable/geist-mono";
import "@risinghq/ui/theme.css";
import "@risinghq/ui/theme/components.css";
import "./tokens.css";
import "./app.css";
import App from "./App.svelte";

mount(App, { target: document.getElementById("app")! });
