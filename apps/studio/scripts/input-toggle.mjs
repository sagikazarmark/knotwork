// Keep upstream daisyUI native-input toggle styling, including sizes, states,
// print and forced colours. Its optional wrapper/icon selectors have universal
// nth-child subjects that make Chrome restyle unrelated SVG siblings on edits.
// Do this at generation time: overriding those rules cannot undo invalidation.
import plugin from "tailwindcss/plugin";
import toggle from "daisyui/components/toggle/object.js";

export function inputToggleRules(rules = toggle) {
  // daisyUI 5.8 nests layers and state selectors under each utility.
  return Object.fromEntries(Object.entries(rules).flatMap(([key, value]) => {
    const native = key.split(", ").filter(arm => !arm.startsWith(">") && !arm.includes(":has("));
    if (!native.length) return [];
    return [[native.join(", "), typeof value === "object" ? inputToggleRules(value) : value]];
  }));
}

export default plugin(({ addComponents }) => addComponents(inputToggleRules()));
