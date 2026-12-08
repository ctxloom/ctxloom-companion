# Messages for companion-contract's errors. Each id is an error's code without
# the crate's name, which the build prefixes (coded_diagnostic::build); the
# variables are its args.

version-syntax = the version answer is not a JSON object of the expected shape: { $detail }
version-missing = the version answer has no version
version-bad = the version answer's { $field } is not a number from 0 to 4294967295
loadout-syntax = the loadout is not YAML the reader accepts (line { $line }): { $cause }
loadout-shape = the loadout's { $path } is the wrong shape: { $detail }
loadout-empty = the loadout declares neither a run section nor an init section ({ $bytes } bytes)
version-envelope = the version answer is an envelope of a version this reader does not read
version-failed = the version answer is an envelope that carries an error, not an answer

violation-key-not-allowed = { $path } has a key the companion standard does not allow: { $key }
violation-premise-prefix = the premise of { $path } does not start with "You are about to"
violation-premise-too-long = the premise of { $path } is { $chars } characters, over the limit of { $max }
violation-premise-not-one-sentence = the premise of { $path } is more than one sentence
violation-fragment-too-long = the fragment { $path } is { $chars } characters, over the limit of { $max }
violation-always-loaded-too-long = the always-loaded fragment { $path } is { $chars } characters, over the limit of { $max }
violation-skeleton-missing = the fragment { $path } lacks its skeleton part: { $part }
violation-hook-command-is-one-string = the hook { $path } gives its command as one string to be split; use command and args
violation-hook-args-missing = the hook { $path } has no args
violation-hook-not-hook-subcommand = the hook { $path } does not run `<tool> hook <purpose>`
violation-hook-wrong-program = the hook { $path } runs { $command }, not { $program }
