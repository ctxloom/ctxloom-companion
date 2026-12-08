# Messages for companion-contract's errors. Each id is an error's code without
# the crate's name, which the build prefixes (coded_diagnostic::build); the
# variables are its args.

version-syntax = the version answer is not a JSON object of the expected shape: { $detail }
version-missing = the version answer has no version
version-bad = the version answer's { $field } is not a number from 0 to 4294967295
loadout-syntax = the loadout is not YAML the reader accepts (line { $line }): { $cause }
loadout-shape = the loadout's { $path } is the wrong shape: { $detail }
loadout-empty = the loadout declares neither a run section nor an init section ({ $bytes } bytes)
