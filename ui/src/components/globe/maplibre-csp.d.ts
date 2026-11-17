// The CSP build of MapLibre GL (its worker is a file of the program, not a blob: URL, which
// the window's content security policy forbids). Same API as the normal build.
declare module "maplibre-gl/dist/maplibre-gl-csp.js" {
  import maplibregl from "maplibre-gl";
  export * from "maplibre-gl";
  export default maplibregl;
}
