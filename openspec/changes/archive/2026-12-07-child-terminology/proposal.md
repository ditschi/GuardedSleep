# Child for the person, baby device for the role

## Why

The owner prefers "child" over "baby" (2026-12-06): monitors run well into the toddler years, and "your child" fits every age. The planner's recommendation, confirmed by the owner the same day: say "child" wherever the copy means the person, keep "baby device" for the device role, because "baby monitor" is the category people search for and the product's name ("Privacy Baby Monitor"); the code keeps the role name `baby` (core, FFI, protocol, test ids), where a rename costs a lot and no user sees it.

`i18n` "Copy conventions" already says the English catalogue calls the baby "the child", but nothing checks it, one string still says "this baby", and the role exception is not written down.

## What Changes

- `i18n` "Copy conventions" names the split: the person is "the child", the device role is "baby device"; code identifiers, test ids and protocol names are out of scope.
- `i18n-gen` fails when an English value uses "baby" outside "baby device" or "baby devices".
- The English strings that break the rule are fixed and their translations refreshed (`machineTranslated`).

## Impact

- Specs: `i18n` (MODIFIED "Copy conventions").
- Code: `crates/i18n-gen` (one check), `locales/*.json` (a handful of values).
- Not changed: role names in code, `testTag`s, the protocol, the glossary's DSL terms (`the baby` there names the device role in tests).
