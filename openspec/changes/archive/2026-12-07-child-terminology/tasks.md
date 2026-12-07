# Tasks

## 0. Preconditions

- [x] 0.1 None beyond `main`.

## 1. Slice: Baby outside the role name fails (failure), Child named as child, Device keeps its role name

- [x] 1.1 Red: unit test in `crates/i18n-gen` for the check (a value "Your baby is making sounds" fails with key and word; "Connected to the baby device" passes) and a test that runs the check on `locales/en.json`; markers `spec: i18n/baby-outside-the-role-name-fails-failure`, `child-named-as-child`, `device-keeps-its-role-name`.
- [x] 1.2 Green: the check (D1), the en values that break it fixed, their translations refreshed with `machineTranslated`, `just gen`.
- [x] 1.3 Commit.

## 2. Closing checks

- [x] 2.1 `just spec-check`, `just lint`, `just test` (background).
