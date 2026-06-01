{
  perSystem =
    { config, pkgs, ... }:
    let
      wildStdenv = pkgs.useWildLinker pkgs.gcc16Stdenv;
    in
    {
      devShells.default = pkgs.mkShell.override { stdenv = wildStdenv; } {
        name = "sneaky-secrets";

        inputsFrom = builtins.attrValues config.packages;

        packages =
          (with pkgs; [
            # Nix lsp ❄️
            nil

            # Debugging 🦀
            lldb

            asciinema
            asciinema-agg

            # Dependencies 📦
            cargo-edit
            cargo-udeps
            cargo-machete

            # File watcher 👀
            bacon

            cargo-deny

            # Misc ❔
            cargo-msrv
            cargo-sort

            # Next gen testing 🧪
            cargo-nextest
            cargo-flamegraph
            cargo-mutants
            cargo-tarpaulin
          ])
          ++ [
            (pkgs.writeShellApplication {
              name = "record-demo";
              runtimeInputs = [
                config.packages.default
              ]
              ++ (with pkgs; [
                asciinema
                asciinema-agg
                lsd
              ]);
              text = ''
                asciinema rec --overwrite demo.cast --command "lsd --icon always | sneaky-secrets" --headless --return
                agg demo.cast demo.gif
              '';
            })
          ];
      };
    };
}
