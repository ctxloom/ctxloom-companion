# companion-contract diagnostics

Generated from the crate's en-US catalog by `coded_diagnostic::catalog::page`: change the catalog, not this page.

## companion-contract-loadout-empty

```fluent
the loadout declares neither a run section nor an init section ({ $bytes } bytes)
```

Args: `bytes`.

## companion-contract-loadout-shape

```fluent
the loadout's { $path } is the wrong shape: { $detail }
```

Args: `detail`, `path`.

## companion-contract-loadout-syntax

```fluent
the loadout is not YAML the reader accepts (line { $line }): { $cause }
```

Args: `cause`, `line`.

## companion-contract-version-bad

```fluent
the version answer's { $field } is not a number from 0 to 4294967295
```

Args: `field`.

## companion-contract-version-envelope

```fluent
the version answer is an envelope of a version this reader does not read
```

Args: none.

## companion-contract-version-failed

```fluent
the version answer is an envelope that carries an error, not an answer
```

Args: none.

## companion-contract-version-missing

```fluent
the version answer has no version
```

Args: none.

## companion-contract-version-syntax

```fluent
the version answer is not a JSON object of the expected shape: { $detail }
```

Args: `detail`.

## companion-contract-violation-always-loaded-too-long

```fluent
the always-loaded fragment { $path } is { $chars } characters, over the limit of { $max }
```

Args: `chars`, `max`, `path`.

## companion-contract-violation-fragment-too-long

```fluent
the fragment { $path } is { $chars } characters, over the limit of { $max }
```

Args: `chars`, `max`, `path`.

## companion-contract-violation-hook-args-missing

```fluent
the hook { $path } has no args
```

Args: `path`.

## companion-contract-violation-hook-command-is-one-string

```fluent
the hook { $path } gives its command as one string to be split; use command and args
```

Args: `path`.

## companion-contract-violation-hook-not-hook-subcommand

```fluent
the hook { $path } does not run `<tool> hook <purpose>`
```

Args: `path`.

## companion-contract-violation-hook-wrong-program

```fluent
the hook { $path } runs { $command }, not { $program }
```

Args: `command`, `path`, `program`.

## companion-contract-violation-key-not-allowed

```fluent
{ $path } has a key the companion standard does not allow: { $key }
```

Args: `key`, `path`.

## companion-contract-violation-premise-not-one-sentence

```fluent
the premise of { $path } is more than one sentence
```

Args: `path`.

## companion-contract-violation-premise-prefix

```fluent
the premise of { $path } does not start with "You are about to"
```

Args: `path`.

## companion-contract-violation-premise-too-long

```fluent
the premise of { $path } is { $chars } characters, over the limit of { $max }
```

Args: `chars`, `max`, `path`.

## companion-contract-violation-skeleton-missing

```fluent
the fragment { $path } lacks its skeleton part: { $part }
```

Args: `part`, `path`.
