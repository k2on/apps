# An Ark app, from its directory (ui/docs/app.md, "Generated, Not
# Committed"): Expo's Continuous Native Generation, in nix. An app commits
# its app.toml, its icon.svg and its Rust (its crate at its root, its
# routes in src/app, its core and demo crates in src/core and src/demo,
# server/); this generates everything native:
#
#   crates      the app's generated crates, in crate2nix's form, for
#               nix/rust.nix to resolve and build beside the workspace's:
#               `<id>-gen`, a main (ui/prebuild.py's `views`) linking the
#               app's crate with ark-ui-gen's command line over its
#               declaration, which writes its #[view]s as SwiftUI and
#               Compose and prints its manifest (`manifest`); `<id>-ffi`, the phones' library;
#               `<id>-web` (`webCrate`), the browser's page: its module,
#               and natively its export (`webSrc`); and `<id>-desktop`, the
#               desktop's window (`desktopSrc`).
#   ui          what the generator writes for the app: <Name>.swift, <Name>.kt.
#   native      the app's native projects (ui/prebuild.py): ios/ (XcodeGen's
#               project, the asset catalog, the icon, the entitlements) and
#               android/ (Gradle's project, the manifest, the resources), each
#               with the generated views and the app's entry points over the
#               app library (the `@main`, the Application and the activity,
#               the screens' holders; ui/docs/app.md, "The App Library");
#               laid out under `<app>/.native/`, where a build of the app's
#               source puts them.
#   prebuild    `nix run .#<app>-prebuild`: the same into the working tree,
#               with the phones' libraries linked beside them, for Xcode and
#               Android Studio (Expo's `npx expo prebuild`).
#
# The app's builds (`<app>-apk`, `<app>-ios-simulator`, `<app>-ios-archive`,
# `<app>-macos`) are flake.nix's, over `native`.
{ lib, self }:
let
  toml = path: builtins.fromTOML (builtins.readFile (self + "/${path}"));
  # The package at `d` (from the repository's root), or null.
  packageAt = d: if builtins.pathExists (self + "/${d}/Cargo.toml") then (toml "${d}/Cargo.toml").package.name else null;
  # An app: its app.toml, and what its Cargo says beside it, as
  # ui/prebuild.py's `app_of` derives it — its crate (`<dir>`), and for an
  # app with data its domain (`<dir>/src/core`'s `shared`), its demo
  # (`<dir>/src/demo`), its scheme (its id) and the object its phones hold
  # (`<Name>Host`). What its crate declares (its screens, what crosses) is
  # its manifest's, read by ui/prebuild.py, never here.
  read = dir:
    let
      a = toml "${dir}/app.toml" // { inherit dir; };
      crate = packageAt dir;
      core = packageAt "${dir}/src/core";
      demo = packageAt "${dir}/src/demo";
    in
    a // lib.optionalAttrs (crate != null) { inherit crate; }
    // lib.optionalAttrs (crate != null && core != null) {
      scheme = a.id;
      ffi = { host = "${a.name}Host"; domain = "${lib.replaceStrings [ "-" ] [ "_" ] core}::shared"; } // lib.optionalAttrs (demo != null) { inherit demo; };
    };
in
rec {
  inherit read;

  # The Cargo manifests ui/prebuild.py reads of an app beside its app.toml:
  # its crate's, its domain's and its demo's.
  cargoFiles = a: lib.filter (f: builtins.pathExists (self + "/${f}"))
    [ "${a.dir}/Cargo.toml" "${a.dir}/src/core/Cargo.toml" "${a.dir}/src/demo/Cargo.toml" ];

  # The app's manifest (ui/docs/app.md, "The App's Declaration"): what its
  # crate declares (`ark_router::routes!` over its src/app) — its screens and their views, its
  # shell, what crosses to its phones — as JSON, printed by its generator
  # (`<id>-gen manifest`, built by `build`), which ui/prebuild.py reads
  # (`ARK_MANIFEST`) for its phones' library and entry points.
  manifest = pkgs: build: a:
    let gen = build { packageId = "${a.id}-gen"; }; in
    pkgs.runCommand "${a.id}-manifest.json" { } ''
      ${gen}/bin/${a.id}-gen manifest > $out
    '';

  # The generator's main for the app in `dir`: its source, one line,
  # written by ui/prebuild.py (`views`): ark-ui-gen's command line over its
  # crate's declaration (`App`), which writes its #[view]s as SwiftUI and
  # Compose and prints its manifest. No crate of the app's is committed for
  # it.
  genMain = pkgs: a:
    let
      files = [ "ui/prebuild.py" "${a.dir}/app.toml" ] ++ cargoFiles a;
      src = lib.cleanSourceWith {
        src = self;
        filter = path: _:
          let p = lib.removePrefix "${toString self}/" (toString path); in
          lib.elem p files || lib.any (f: lib.hasPrefix "${p}/" f) files;
      };
    in
    pkgs.runCommand "${a.id}-gen-src" { nativeBuildInputs = [ pkgs.python3 ]; } ''
      cd ${src}
      python3 ui/prebuild.py views ${a.dir} --root . --out $out/src/main.rs
    '';

  # The phones' library, generated (ui/prebuild.py's `ffi`, from the app's
  # manifest): `<id>-ffi` (lib and UniFFI namespace
  # `<id>_ffi`), the UniFFI twins of what crosses and the objects the phone
  # holds over the app's crate, run by ark-ffi's `Hosted`, as a static
  # library (the iPhone, the Mac) and a shared one (Android). Its `lib.rs`,
  # and the Cargo.toml the iPhone's cargo build adds to the workspace at
  # `<dir>/.ffi` (nix/rust.nix builds the same crate from `crates` below).
  # Nothing of it is committed.
  ffiSrc = pkgs: cargoMetadata: manifest: a:
    let
      members = map (m: normal "rust/${m}") (builtins.fromTOML (builtins.readFile (self + "/rust/Cargo.toml"))).workspace.members;
      files = [ "ui/prebuild.py" "${a.dir}/app.toml" "rust/Cargo.toml" ] ++ cargoFiles a ++ map (m: "${m}/Cargo.toml") members;
      src = lib.cleanSourceWith {
        src = self;
        filter = path: _:
          let p = lib.removePrefix "${toString self}/" (toString path); in
          lib.elem p files || lib.any (f: lib.hasPrefix "${p}/" f) files
          || p == "modules" || (lib.hasPrefix "modules/" p && (lib.length (lib.splitString "/" p) == 2 || baseNameOf p == "module.toml"));
      };
    in
    pkgs.runCommand "${a.id}-ffi-src" { nativeBuildInputs = [ pkgs.python3 ]; } ''
      cd ${src}
      export ARK_CARGO_METADATA=${cargoMetadata}
      python3 ui/prebuild.py ffi ${a.dir} --root . --manifest ${manifest} --out $out
    '';
  # The browser's page, generated (ui/prebuild.py's `web`, from app.toml and
  # the app's Cargo, the phones' library's twin): `<id>-web`'s main.rs and
  # Cargo.toml, run by arkui-web's `WebHost` over the app's part of its host
  # (its crate's declared `App`) with the browser's
  # device of each module whose module.toml says `[web]`, its icon and the
  # look and files its `[web]` names beside it; and, for an app drawn in the
  # browser alone, the page that loads it, index.html, with favicon.svg.
  # Nothing of it is committed; a cargo build adds the crate to the
  # workspace at `<dir>/.web`.
  webSrc = pkgs: cargoMetadata: a:
    let
      members = map (m: normal "rust/${m}") (builtins.fromTOML (builtins.readFile (self + "/rust/Cargo.toml"))).workspace.members;
      w = a.web or { };
      look = map (f: "${a.dir}/${f}") ((w.css or [ ]) ++ (w.files or [ ]) ++ lib.optional (w ? head) w.head);
      files = [ "ui/prebuild.py" "${a.dir}/app.toml" "${a.dir}/${a.icon.svg or "icon.svg"}" "rust/Cargo.toml" ]
        ++ look ++ cargoFiles a ++ map (m: "${m}/Cargo.toml") members;
      src = lib.cleanSourceWith {
        src = self;
        filter = path: _:
          let p = lib.removePrefix "${toString self}/" (toString path); in
          lib.elem p files || lib.any (f: lib.hasPrefix "${p}/" f) files
          || p == "modules" || (lib.hasPrefix "modules/" p && (lib.length (lib.splitString "/" p) == 2 || baseNameOf p == "module.toml"));
      };
    in
    pkgs.runCommand "${a.id}-web-src" { nativeBuildInputs = [ pkgs.python3 ]; } ''
      cd ${src}
      export ARK_CARGO_METADATA=${cargoMetadata}
      python3 ui/prebuild.py web ${a.dir} --root . --out $out
    '';
  webName = a: "${a.id}-web";
  # The desktop's window, generated (ui/prebuild.py's `desktop`, from
  # app.toml, the page's twin): `<id>-desktop`'s main.rs and Cargo.toml, run
  # by arkui's `DesktopHost` over the app's crate with arkui's feature for
  # the desktop's device of each module whose module.toml says `[desktop]`,
  # its icon beside it. Nothing of it is committed; a cargo build adds the
  # crate to the workspace at `<dir>/.desktop`.
  desktopSrc = pkgs: cargoMetadata: a:
    let
      members = map (m: normal "rust/${m}") (builtins.fromTOML (builtins.readFile (self + "/rust/Cargo.toml"))).workspace.members;
      files = [ "ui/prebuild.py" "${a.dir}/app.toml" "${a.dir}/${a.icon.svg or "icon.svg"}" "rust/Cargo.toml" ] ++ cargoFiles a ++ map (m: "${m}/Cargo.toml") members;
      src = lib.cleanSourceWith {
        src = self;
        filter = path: _:
          let p = lib.removePrefix "${toString self}/" (toString path); in
          lib.elem p files || lib.any (f: lib.hasPrefix "${p}/" f) files
          || p == "modules" || (lib.hasPrefix "modules/" p && (lib.length (lib.splitString "/" p) == 2 || baseNameOf p == "module.toml"));
      };
    in
    pkgs.runCommand "${a.id}-desktop-src" { nativeBuildInputs = [ pkgs.python3 ]; } ''
      cd ${src}
      export ARK_CARGO_METADATA=${cargoMetadata}
      python3 ui/prebuild.py desktop ${a.dir} --root . --out $out
    '';
  desktopName = a: "${a.id}-desktop";
  # The crates the window names (ui/prebuild.py's `desktop_crates`).
  desktopCrates = a: lib.unique ([ a.crate (lib.replaceStrings [ "_" ] [ "-" ] (lib.head (lib.splitString "::" a.ffi.domain))) ]
    ++ lib.optional (a.ffi ? demo) a.ffi.demo
    ++ [ "ark" "ark-peer" ]);
  # Whether the app takes a dynamic theme: its crate turns on ark-app's
  # `dynamic-theme` (ui/prebuild.py's `dynamic_theme`, ui/docs/theme.md).
  # Each toolkit's dynamic theme is then built into it, and otherwise none.
  dynamicTheme = a:
    let d = ((builtins.fromTOML (builtins.readFile (self + "/${a.dir}/Cargo.toml"))).dependencies or { })."ark-app" or { }; in
    a ? crate && builtins.isAttrs d && lib.elem "dynamic-theme" (d.features or [ ]);
  # arkui's features for the desktop's devices (module.toml's `[desktop]`),
  # and its dynamic theme for an app that takes it.
  desktopFeatures = a: [ "host" ] ++ lib.optional (dynamicTheme a) "dynamic-theme" ++ map (m: m.toml.desktop.feature) (lib.filter (m: (m.toml.desktop or { }) ? feature) (modulesOf a));
  # Whether the app's pages are written ahead (`[web] modes` has `ssg`):
  # its page's crate is its export too, built natively.
  webStatic = a: lib.elem "ssg" ((a.web or { }).modes or [ "spa" ]);
  # The crates the page names (ui/prebuild.py's `web_crates`): the app's,
  # its domain's and its demo's where it has data, and the runtime's.
  webCrates = a:
    let f = a.ffi or { }; in
    lib.unique ([ a.crate ]
      ++ lib.optional (f ? domain) (lib.replaceStrings [ "_" ] [ "-" ] (lib.head (lib.splitString "::" f.domain)))
      ++ lib.optional (f ? demo) f.demo
      ++ (if f ? domain then [ "ark" "ark-app" "ark-peer" ] else [ "ark-app" ]));
  # The page's crate, in crate2nix's form (ui/prebuild.py's `web_cargo`):
  # for wasm32 the module, arkui-web's `csr` (the SPA) or `hydrate` (a page
  # written ahead, taken over); natively, for an app written ahead, the
  # export, arkui-web's `ssr` and the app's crate with its own features.
  webCrate = pkgs: cargoMetadata: a:
    let
      wasm = { target, features }: ("wasm32" == target."arch" or null);
      native = { target, features }: ("wasm32" != target."arch" or null);
    in
    {
      crateName = webName a;
      version = "0.1.0";
      edition = "2021";
      src = webSrc pkgs cargoMetadata a;
      crateBin = [{ name = webName a; path = "main.rs"; requiredFeatures = [ ]; }];
      dependencies = map (c: { name = c; packageId = c; } // lib.optionalAttrs (c == "ark-peer" || (c == a.crate && webStatic a) || bare a c) { usesDefaultFeatures = false; }) (webCrates a)
        ++ map (m: { name = m; packageId = m; features = [ "web" ]; target = wasm; }) (webModules a)
        ++ (if webStatic a then [
          { name = "arkui-web"; packageId = "arkui-web"; usesDefaultFeatures = false; features = [ "hydrate" ] ++ lib.optional (dynamicTheme a) "dynamic-theme"; target = wasm; }
          { name = "arkui-web"; packageId = "arkui-web"; usesDefaultFeatures = false; features = [ "ssr" ]; target = native; }
          { name = a.crate; packageId = a.crate; target = native; }
        ] else [
          ({ name = "arkui-web"; packageId = "arkui-web"; usesDefaultFeatures = false; } // lib.optionalAttrs (dynamicTheme a) { features = [ "dynamic-theme" ]; })
        ]);
      features = if webStatic a then { } else { default = [ "csr" ]; csr = [ "arkui-web/csr" ]; };
    };
  # The modules whose browser device the page registers (module.toml's `[web]`).
  webModules = a: map (m: m.name) (lib.filter (m: m.toml ? web) (modulesOf a));

  # `money/../modules/ark-camera` as `modules/ark-camera`.
  normal = p: lib.concatStringsSep "/" (lib.foldl'
    (acc: seg: if seg == ".." then lib.init acc else if seg == "." || seg == "" then acc else acc ++ [ seg ])
    [ ] (lib.splitString "/" p));
  # The device modules an app takes on: the crates its app crate
  # (`<dir>`) depends on, directly or through its other path
  # dependencies (normal and build, never dev, never one a feature turns
  # on: arkui's desktop devices are the desktop's, not every app's), whose Cargo.toml says
  # `[package.metadata.ark] module` — what ui/prebuild.py reads of `cargo
  # metadata`, read here off the same manifests while nix evaluates. Each
  # by its crate's name, with its module.toml.
  modulesOf = a:
    let
      manifest = dir: builtins.fromTOML (builtins.readFile (self + "/${dir}/Cargo.toml"));
      paths = dir:
        let m = manifest dir; in
        lib.concatMap (d: lib.optional (builtins.isAttrs d && d ? path && !(d.optional or false)) (normal "${dir}/${d.path}"))
          (builtins.attrValues ((m.dependencies or { }) // (m.build-dependencies or { })));
      reached = builtins.genericClosure {
        startSet = [{ key = a.dir; }];
        operator = item: map (key: { inherit key; }) (paths item.key);
      };
      isModule = dir: ((manifest dir).package.metadata.ark.module or null) != null;
    in
    lib.optionals (a ? crate) (map
      (r: {
        name = (manifest r.key).package.name;
        toml = builtins.fromTOML (builtins.readFile (self + "/${r.key}/${(manifest r.key).package.metadata.ark.module}"));
      })
      (lib.filter (r: isModule r.key) reached));
  # ark-ffi's feature for each module whose device the phone hands the
  # process (module.toml's `[phone]`): `camera` for ark-camera.
  arkFfiFeatures = a: lib.optional (dynamicTheme a) "dynamic-theme" ++ map (m: lib.removePrefix "ark-" m.name) (lib.filter (m: m.toml ? phone) (modulesOf a));

  # Whether `c` is the app's demo crate, which every generated target links
  # without its defaults (ui/prebuild.py's `bare`).
  bare = a: c: c == ((a.ffi or { }).demo or null);

  ffiName = a: "${a.id}-ffi";
  ffiLib = a: "${a.id}_ffi";
  # The crates the library names, by their packages' names: the app's, its
  # domain's and its demo's, and the runtime's (ui/prebuild.py's
  # `ffi_crates`, which holds every twin to one of them).
  ffiCrates = a: lib.unique ([ a.crate ]
    ++ [ (lib.replaceStrings [ "_" ] [ "-" ] (lib.head (lib.splitString "::" a.ffi.domain))) ]
    ++ lib.optional (a.ffi ? demo) a.ffi.demo
    ++ [ "ark" "ark-app" ]);
  # Android's features are the library's default; the iPhone's build takes
  # none. Each is a module's (module.toml's `[phone] <platform>-features`:
  # the scanner's corner model on Android).
  ffiFeatures = a: platform: map (f: "ark-ffi/${f}") (lib.concatMap (m: (m.toml.phone or { })."${platform}-features" or [ ]) (modulesOf a));

  # The app's generated crates, in crate2nix's form (nix/rust.nix's
  # `extraCrates`); `manifestOf` gives an app's manifest, which its phones'
  # library is written from. An app of Kotlin alone (no `crate`:
  # revelation) has none.
  crates = pkgs: cargoMetadata: manifestOf: dir:
    let a = read dir; in lib.optionalAttrs (a ? crate && a ? ffi) {
      "${ffiName a}" = {
        crateName = ffiName a;
        version = "0.1.0";
        edition = "2021";
        src = ffiSrc pkgs cargoMetadata (manifestOf a) a;
        libPath = "lib.rs";
        libName = ffiLib a;
        type = [ "lib" "cdylib" "staticlib" ];
        dependencies = map (c: { name = c; packageId = c; } // lib.optionalAttrs (bare a c) { usesDefaultFeatures = false; }) (ffiCrates a) ++ [
          { name = "ark-ffi"; packageId = "ark-ffi"; features = arkFfiFeatures a; }
          { name = "uniffi"; packageId = "uniffi"; usesDefaultFeatures = false; }
        ];
        # Android's are its default; the iPhone's build takes none.
        features = { default = ffiFeatures a "android"; };
      };
    } // lib.optionalAttrs (a ? crate && lib.elem "web" (a.platforms or [ ])) {
      "${webName a}" = webCrate pkgs cargoMetadata a;
    } // lib.optionalAttrs (a ? crate && a ? ffi && lib.elem "desktop" (a.platforms or [ ])) {
      "${desktopName a}" = {
        crateName = desktopName a;
        version = "0.1.0";
        edition = "2021";
        src = desktopSrc pkgs cargoMetadata a;
        crateBin = [{ name = desktopName a; path = "main.rs"; requiredFeatures = [ ]; }];
        dependencies = map (c: { name = c; packageId = c; } // lib.optionalAttrs (c == "ark-peer" || bare a c) { usesDefaultFeatures = false; }) (desktopCrates a) ++ [
          { name = "arkui"; packageId = "arkui"; features = desktopFeatures a; }
        ];
        features = { };
      };
    } // lib.optionalAttrs (a ? crate && a ? ffi) {
      "${a.id}-gen" = {
        crateName = "${a.id}-gen";
        version = "0.1.0";
        edition = "2021";
        src = genMain pkgs a;
        crateBin = [{ name = "${a.id}-gen"; path = "src/main.rs"; requiredFeatures = [ ]; }];
        dependencies = [
          { name = a.crate; packageId = a.crate; }
          { name = "ark-app"; packageId = "ark-app"; }
          { name = "ark-ui-gen"; packageId = "ark-ui-gen"; }
        ];
        features = { };
      };
    };

  # The app's packages: `build` is flake.nix's `crate` (a crate of the
  # workspace, or of `crates`, for the host); `only` its source filter.
  packages = { pkgs, build, only, bundlePrefix, cargoMetadata }: dir:
    let
      a = read dir;
      gen = build { packageId = "${a.id}-gen"; };
      # What its crate declares, for its phones' entry points and library.
      declared = if a ? ffi then manifest pkgs build a else null;
      # Its screens' SwiftUI and Compose; none for an app with no data.
      # Every view its manifest names is among them.
      ui = if declared != null then pkgs.runCommand "${a.id}-ui" { nativeBuildInputs = [ pkgs.python3 ]; } ''
        ${gen}/bin/${a.id}-gen write $out --package ${a.android.package or "dev.${a.id}.android"}
        cd ${only ([ "ui/prebuild.py" "${dir}/app.toml" ] ++ cargoFiles a)}
        export ARK_CARGO_METADATA=${cargoMetadata}
        python3 ui/prebuild.py views ${dir} --root . --manifest ${declared} --written $out
      '' else null;
      # What an app with no crate (no generator) is given in place of its
      # views: the theme's own colours, which its splash and icon take.
      views = if ui != null then ui else pkgs.runCommand "${a.id}-theme" { } ''
        ${build { packageId = "ark-ui-gen"; }}/bin/ark-theme views $out
      '';
      native = pkgs.runCommand "${a.id}-native" {
        nativeBuildInputs = [ pkgs.python3 pkgs.librsvg ];
        # Of the app's directory, only what ui/prebuild.py's `write` reads:
        # its app.toml, its icon, its native/ (each phone's own code and
        # resources) and its own modules; not its Rust, its server or its
        # seed, an edit to which would otherwise write the same projects
        # again and build every phone's app over them.
        # ui/swift's sources, which the app's local ArkUI package links
        # (`write_swift_package`).
        src = only ([ "ui/prebuild.py" "ui/swift/Sources/ArkUICore" "ui/swift/Sources/ArkUI" "modules"
          "${dir}/app.toml" "${dir}/${a.icon.svg or "icon.svg"}" "${dir}/native" "${dir}/modules" ] ++ cargoFiles a);
      } ''
        cd $src
        # Its device modules: its crate's dependencies, in the workspace's metadata.
        export ARK_CARGO_METADATA=${cargoMetadata}
        python3 ui/prebuild.py write ${dir} --views ${views} ${lib.optionalString (ui != null) "--manifest ${declared}"} --bundle-prefix ${bundlePrefix} --out $out/${dir}/.native
      '';
    in
    {
      inherit a gen ui native;
      manifest = declared;
      # From the repository's root: the projects, writable, and the phones'
      # libraries where the projects look for them (`../ffi/<platform>`),
      # when `libs` names them.
      prebuild = libs: pkgs.writeShellApplication {
        name = "${a.id}-prebuild";
        text = ''
          if [ ! -f ${dir}/app.toml ]; then
            echo "${a.id}-prebuild: run from the repository's root (no ${dir}/app.toml here)" >&2
            exit 1
          fi
          rm -rf ${dir}/.native/ios ${dir}/.native/android
          mkdir -p ${dir}/.native/ffi
          cp -r --no-preserve=mode ${native}/${dir}/.native/. ${dir}/.native/
          ${lib.concatStrings (lib.mapAttrsToList (platform: path: ''
            ln -sfn ${path} ${dir}/.native/ffi/${platform}
          '') libs)}
          echo "${dir}/.native: ios/ (xcodegen generate, then open ${a.apple.product or a.name}.xcodeproj) and android/ (open in Android Studio)"
        '';
      };
    };
}
