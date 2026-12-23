declare module "*.wasm?init" {
  export default function init(): Promise<WebAssembly.Instance>;
}
