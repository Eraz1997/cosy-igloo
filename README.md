# Cosy Igloo 🧊

Cosy Igloo helps you keep your old-fashioned home warm and save gas. Written in Rust and TypeScript with love, meant to be deployed on Kiwi.

## Build

You only need the **Seeed Studio Xiao ESP32C3** and a **~5V hobby servo motor** for this project. Wire `VBUS` to the servo supply, `GND` to the servo ground, and `D1` to the servo control, that's all you need to solder. You will also need a 5V power adapter supporting roughly 1A.

You'll need to build an enclosure ensuring the system can pinch the heater control case and make the servo pinch the heater control knob so that it can turn it easily.

To deploy the firmware, attach the microcontroller, set up the development environment following the [guidelines](./CONTRIBUTING.md), and deploy the firmware:

```shell
mise run firmware:deploy
```

## Installation 🍓

1. Install Docker ([guide](https://docs.docker.com/engine/install/))
1. `docker run --rm -it ghcr.it/eraz1997/cosy-igloo@sha256:<latest-version-hash>`

## Development 👨‍💻

Refer to the [development guidelines](./CONTRIBUTING.md).
