{
  craneLibrary,
  source,
}:
craneLibrary.cargoDeny {
  pname = "dioxus_kit";
  version = "0.0.0";
  src = source;
  cargoDenyChecks = "licenses";
}
