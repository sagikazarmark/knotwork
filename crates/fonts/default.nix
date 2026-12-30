{
  lib,
  fetchurl,
  linkFarm,
}:

let
  pin = builtins.fromJSON (builtins.readFile ./google-fonts.json);
  base = "https://raw.githubusercontent.com/${pin.repository}/${pin.revision}/${pin.directory}";
  fetch =
    file: sha256:
    fetchurl {
      name = lib.strings.sanitizeDerivationName file;
      url = "${base}/${lib.strings.escapeURL file}";
      inherit sha256;
    };
in
linkFarm "knotwork-pdf-fonts" (builtins.mapAttrs fetch pin.files)
