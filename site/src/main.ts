import { mount } from "svelte";
import "@risinghq/ui/theme/fonts.css";
import "@risinghq/ui/theme.css";
import "@risinghq/ui/theme/components.css";
import "./tokens.css";
import "./app.css";
import App from "./App.svelte";

mount(App, { target: document.getElementById("app")! });
