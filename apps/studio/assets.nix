{
  lib,
  runCommand,
  importNpmLock,
  nodejs,
  just,
}:

let
  modules = importNpmLock.buildNodeModules {
    inherit nodejs;
    npmRoot = ./.;
    derivationArgs.npmFlags = [ "--ignore-scripts" ];
  };
  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [
      ./src
      ./assets
      ./index.html
      ./style.css
      ./scripts/input-toggle.mjs
      ./justfile
      ./package.json
    ];
  };
in
runCommand "knotwork-studio-assets" { passthru = { inherit modules; }; } ''
  cp -R ${src}/. .
  chmod -R u+w assets
  ln -s ${modules}/node_modules node_modules
  ${lib.getExe just} css
  mv assets "$out"
''
