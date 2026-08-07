{ inputs, ... }: {
  imports = [ inputs.treefmt-nix.flakeModule ];

  perSystem =
    { lib, pkgs, ... }:
    let
      tomlFormat = pkgs.formats.toml { };
    in
    {
      treefmt.programs = {
        deadnix.enable = true;
        statix.enable = true;
        nixf-diagnose.enable = true;
        nixfmt = {
          enable = true;
          strict = true;
        };

        prettier.enable = true;

        shellcheck.enable = true;
        shfmt.enable = true;

        rustfmt.enable = true;
        taplo.enable = true;
        typos = {
          enable = true;
          sort = true;
          isolated = true;
          configFile = toString (
            tomlFormat.generate "typos" { default.extend-words = lib.flip lib.genAttrs (w: w) [ "ba" ]; }
          );
        };
      };
    };
}
