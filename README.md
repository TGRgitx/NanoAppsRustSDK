# NanoApps Rust SDK

## Stage: Alpha
## Status:
- [x] Work with memory(manual)
- [x] Create raw apps
- [x] Trace it
- [x] Create any raw primitives
- [X] Touch(even multitouch)
- [X] Proper documentation(almost like that, not ideal but it can be counted)
- [x] Accelerometer
- [X] RTC
- [X] More raw functions (strings and digits render)
- [X] Standard tracing(through panic and runtime errors and warns)
- [X] Hash module (for now there only FNV-1A 32bit)
- [X] Battery
- [X] `clippy` pass(only usual for now)
- [ ] Exit function(postponted till best times)
- [ ] GL
- [ ] LVGL
- [ ] Automatic work with memory
- [ ] Something else

## Templates

You can find it in `templates/`

## Installation

1. Download source and unzip it
2. Go to your NanoApps source folder and paste `rust_sdk` folder in the root of it
3. Paste template(`rust_test` folder) into `apps` folder
4. Open it and change it on your own
5. Build and install it through `./start install <name of your app>`
6. Test it on your iPod

## Docs
You can build it with command: 
`cargo doc` 
in the `sdk_rust` root folder