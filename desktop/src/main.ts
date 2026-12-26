import { mount } from "svelte";
import "./styles/app.css";
import "./styles/views.css";
import App from "./App.svelte";

mount(App, { target: document.getElementById("app")! });
