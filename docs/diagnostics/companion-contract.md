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
