{
  perSystem =
    { config, pkgs, ... }:
    {
      devShells.default = pkgs.mkShell {
        name = "sneaky-secrets";

        inputsFrom = builtins.attrValues config.packages;

        packages = with pkgs; [
          # Nix lsp ❄️
          nil

          # Debugging 🦀
          lldb

          # Dependencies 📦
          cargo-edit
          # cargo-udeps
          cargo-machete

          # File watcher 👀
          bacon

          cargo-deny

          # Misc ❔
          cargo-msrv
          cargo-sort

          # Next gen testing 🧪
          cargo-nextest
          # cargo-flamegraph
          cargo-mutants
          cargo-tarpaulin
        ];
      };
    };
}
