<img src="starter/assets/icon.svg" width="96" alt="">

# Furēmu

Furēmu (フレーム, "frame") is how the apps of Ferrichrome look, behave and are built: a handbook for the design, a handbook for the repository, and a small app that follows both and is the beginning of every new one.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/files-dark.png">
  <img src="docs/images/done-light.png" width="800" alt="The starter: a sidebar in the color of the title bar, and a page with three files that lies on it like a sheet">
</picture>

[Cartlift](https://github.com/ferrichrome/cartlift), [Tapedeck](https://github.com/ferrichrome/tapedeck) and two apps that aren't public came first. What was good in them is here, so the next app begins where they are now and looks like one of the family.

## Start a new app

```sh
python tools/new-app.py Kirinuki '#B83280' ../Kirinuki 'Cuts pictures out of videos'
```

That gives an app with a window, settings, two languages, light and dark, tests, CI, releases and installers, in one color. [A new app](docs/new-app.md) has all steps, up to the settings on GitHub.

The starter is made for Ferrichrome's own apps. To use it for yours, first replace `ferrichrome`, `io.github.ferrichrome` and the name in `LICENSE` with your own.

## Design

Title bar and sidebar are one frame, and the page is a sheet that lies on it. Everything is neutral except for one accent, the color of the icon.

| Chapter | Settles |
|---|---|
| [Principles](docs/design/principles.md) | what decides every argument, and what is left out |
| [Color](docs/design/color.md) | surfaces, text, states, the accent, contrast |
| [Type, space and shape](docs/design/type-and-space.md) | sizes, the scale of spaces, corners, lines, shadows |
| [Layout](docs/design/layout.md) | the window, the sidebar, four kinds of pages |
| [Components](docs/design/components.md) | each piece, and when to use which |
| [Motion](docs/design/motion.md) | what moves and how long |
| [Icons](docs/design/icons.md) | in the window, and the one of the app |
| [Behavior](docs/design/behavior.md) | slow work, undo, errors, keyboard, screen readers |
| [Writing](docs/design/writing.md) | words, numbers, languages |
| [Platforms](docs/design/platforms.md) | Windows and Linux, macOS, the web |
| [Checklist](docs/design/checklist.md) | what to look at before a release |

## Engineering

| Chapter | Settles |
|---|---|
| [Versioning](docs/engineering/versioning.md) | **which pull request causes which version**, and how a release happens |
| [Workflow](docs/engineering/workflow.md) | branches, pull requests, reviews, the rules on GitHub |
| [Repository](docs/engineering/repository.md) | which files there are, names, documents |
| [CI and CD](docs/engineering/ci.md) | the workflows and the rules for them |
| [Testing](docs/engineering/testing.md) | what is tested and how |
| [Code](docs/engineering/code.md) | structure, style, Rust, GPUI, dependencies |
| [Security](docs/engineering/security.md) | files, secrets, the net, the supply chain |
| [Packaging](docs/engineering/packaging.md) | installers, how they are checked, updates |
| [Agents](docs/engineering/agents.md) | working with AI |

[Decisions](docs/decisions.md) says where each rule comes from, and why it is this one.

## Tools

They need Python 3.11 or newer and nothing else, `icons.py` also Chrome or Edge.

| | |
|---|---|
| `tools/new-app.py` | makes a new app from the starter |
| `tools/accent.py` | works out all accent colors from the one of the icon, readable in light and dark; also as CSS |
| `tools/icons.py` | makes `app.ico` and the PNG files from the two drawings |
| `tools/pictures.sh` | takes the pictures in this handbook |
| `tools/links.py` | checks the links between the documents |
| `tools/follows.py` | runs in an app and says what there isn't as Furēmu has it now; `--fix` takes it over |
| `./check.sh` | all checks, and an app made from the starter |

## Versions of Furēmu

Furēmu follows its own [versioning](docs/engineering/versioning.md). Apps always follow what is on `main`: their agents load [`RULES.md`](RULES.md) from there when they start, and their CI compares them with it ([`tools/follows.py`](tools/follows.py)). The versions say what changed and since when.

| Title | Means here |
|---|---|
| `feat: …` | a new rule, a new piece, something new in the starter |
| `fix: …` | a rule or a piece was wrong |
| `feat!: …` | an app that followed the last version doesn't follow this one until it changes something |
| `docs: …` | said better, but the same |

After a `feat!` the CI of an app can be red until it follows. The [releases](https://github.com/ferrichrome/furemu/releases) say what to do.

## Contributing

Corrections are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
