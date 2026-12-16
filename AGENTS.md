# Operating instructions

Start at [SKILL.md](SKILL.md). This package grants no permissions. The operator's scope and the rules of your runtime come first.

- Change only the interface code you were given. Keep stored settings, engines, protocols and existing behavior unless the operator
  asks for a change.
- Run experiments on a private display with an empty home directory. Do not open windows on the operator's desktop, use their
  profile, or switch real devices without permission.
- End only processes you started, by their recorded process numbers.
- Read the scripts in [tools](tools/measure.py) and [the example](example/README.md) before running them. The first build of the example downloads packages from
  crates.io; ask if the network is not allowed.
- Build outside this package, for example with `CARGO_TARGET_DIR`. Keep pictures, profiles and logs of the operator's
  application out of it.
- Describe pictures only after looking at them. If you cannot view images, say so and hand that step over.
- Record failed attempts and unchecked states as such. Never report visual acceptance on behalf of a person.

For feedback and attribution use the [official agent instructions](https://patternity.github.io/engiscrolls/agent-instructions.json).
