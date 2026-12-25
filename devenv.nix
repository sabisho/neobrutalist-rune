{
  pkgs,
  lib,
  config,
  ...
}:

let
  # Runtime shared libraries loaded dynamically (`dlopen`) by anomalyco/rune on Linux.
  # Rune has zero link-time -dev dependencies on Linux for windowing/GPU/input.
  runeRuntimeLibs = with pkgs; [
    wayland # libwayland-client.so.0
    libxkbcommon # libxkbcommon.so.0, libxkbcommon-x11.so.0
    libxcb # libxcb.so.1 (X11 backend)
    vulkan-loader # libvulkan.so.1
    fontconfig # libfontconfig.so.1
    icu # libicui18n.so.* (text collation)
    dbus # libdbus-1.so.3 (desktop single-instance)
    libpulseaudio # libpulse.so.0, libpulse-simple.so.0 (PipeWire/PulseAudio)
    alsa-lib # libasound.so.2 (ALSA fallback)
  ];

  runeRev = "fe9b5cfd5409a32d66958d3ecad4645197ae2c75";
  runeUrl = "https://github.com/anomalyco/rune";
  specDir = "/home/sabisho/Projects/UI-Styles/NeoBrutalism/neo-brutalism-spec";
in
{
  # Project metadata & pinned Rune reference (latest verified commit on origin/dev)
  env = {
    RUNE_REPO_URL = runeUrl;
    RUNE_REV = runeRev;
    RUNE_WASM_BINDGEN_VERSION = "0.2.129";
    NEOBRUTALISM_SPEC_DIR = specDir;

    # Keep Nix runtime libs available for Rune's dlopen loaders while preserving
    # any existing LD_LIBRARY_PATH (such as NixOS /run/opengl-driver/lib).
    LD_LIBRARY_PATH = lib.makeLibraryPath runeRuntimeLibs;
  };

  # Native toolchain & build utilities for Rune (Desktop + Web + Android targets)
  packages =
    with pkgs;
    [
      git
      pkg-config
      clang
      python3
      jq
      binaryen # wasm-opt for Rune web --opt / --size builds
      cargo-watch
    ]
    ++ runeRuntimeLibs;

  # Match anomalyco/rune's rust-toolchain.toml (channel 1.99.1, clippy, rustfmt, wasm32)
  # plus Android Rust targets for cross-platform checks.
  languages.rust = {
    enable = true;
    channel = "stable";
    version = "1.99.1";
    components = [
      "rustc"
      "cargo"
      "clippy"
      "rustfmt"
      "rust-analyzer"
      "rust-src"
    ];
    targets = [
      "wasm32-unknown-unknown"
      "aarch64-linux-android"
      "armv7-linux-androideabi"
      "x86_64-linux-android"
    ];
  };

  # Useful helper commands available automatically inside the shell
  scripts = {
    rune-env.exec = ''
      installed_targets=$(ls -1 "$(rustc --print sysroot)/lib/rustlib" 2>/dev/null | grep -E '^(x86_64-unknown-linux-gnu|wasm32-unknown-unknown|aarch64-linux-android|armv7-linux-androideabi|x86_64-linux-android)$' | paste -sd ', ' - || true)
      echo "=== RuneKit Neo-Brutalism Dev Environment ==="
      echo "rustc:        $(rustc --version)"
      echo "cargo:        $(cargo --version)"
      echo "targets:      $installed_targets"
      echo "RUNE_REPO:    $RUNE_REPO_URL"
      echo "RUNE_REV:     $RUNE_REV"
      echo "SPEC_DIR:     $NEOBRUTALISM_SPEC_DIR"
      echo "wasm-opt:     $(command -v wasm-opt >/dev/null 2>&1 && wasm-opt --version || echo 'missing')"
      echo "wasm-bindgen: $(command -v wasm-bindgen >/dev/null 2>&1 && wasm-bindgen --version || echo 'not installed (run: rune-install-wasm-bindgen)')"
      echo "rune cli:     $(command -v rune >/dev/null 2>&1 && rune --version || echo 'not installed (run: rune-install-cli)')"
    '';

    rune-install-cli.exec = ''
      echo "Installing rune-cli from $RUNE_REPO_URL @ $RUNE_REV..."
      cargo install --git "$RUNE_REPO_URL" --rev "$RUNE_REV" rune-cli
    '';

    rune-install-wasm-bindgen.exec = ''
      echo "Installing wasm-bindgen-cli $RUNE_WASM_BINDGEN_VERSION (matches Rune Cargo.lock)..."
      cargo install wasm-bindgen-cli --version "$RUNE_WASM_BINDGEN_VERSION" --locked
    '';

    rune-check-libs.exec = ''
      python3 - <<'PY'
      import ctypes
      libs = [
          "libwayland-client.so.0",
          "libxkbcommon.so.0",
          "libxkbcommon-x11.so.0",
          "libxcb.so.1",
          "libvulkan.so.1",
          "libfontconfig.so.1",
          "libdbus-1.so.3",
          "libpulse.so.0",
          "libpulse-simple.so.0",
          "libasound.so.2",
          "libicui18n.so",
      ]
      failed = 0
      for name in libs:
          try:
              ctypes.CDLL(name)
              print(f"  OK   {name}")
          except OSError as e:
              print(f"  MISS {name} ({e})")
              failed += 1
      raise SystemExit(1 if failed else 0)
      PY
    '';
  };

  enterShell = ''
    export PATH="$HOME/.cargo/bin:$PATH"
    # Preserve NixOS host graphics drivers (/run/opengl-driver/lib) alongside Rune runtime libs.
    if [ -d /run/opengl-driver/lib ]; then
      export LD_LIBRARY_PATH="/run/opengl-driver/lib''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    fi
    rune-env
  '';

  enterTest = ''
    rustc --version
    cargo --version
    rune-check-libs
  '';
}
