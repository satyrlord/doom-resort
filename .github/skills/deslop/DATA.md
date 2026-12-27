# Data and configuration slop

Compare each file with its schema, its loader, and similar entries.

- placeholder values in live data
- keys that the consumer does not support
- duplicate entries with no difference in behavior
- structure that conflicts with similar entries
- paths, URLs, identifiers, or packages that do not resolve
- suppressions and exclusions that no current file needs

Keep an explicit default field in these conditions:

- The schema requires the field.
- The field records an intentional override.
- The field keeps the serialized format stable.

After an edit, validate the data with its parser, its schema check, or the smallest
consumer test.
