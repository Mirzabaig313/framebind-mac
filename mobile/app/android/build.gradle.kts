plugins {
    // The framework's plugin (build-logic) brings AGP 9.5.1 for every module of this root, so
    // `:app` and `:host` apply their Android plugins with no version.
    id("dev.framebind.app") apply false
}

// :host's and :plugin-https's sources are in the framework's folder, which the framework's own
// root builds into each module's build folder there. Two roots that shared those folders would
// overwrite each other's output, so this root builds both into its own.
project(":host") {
    layout.buildDirectory.set(rootProject.layout.projectDirectory.dir("build/host"))
}
project(":plugin-https") {
    layout.buildDirectory.set(rootProject.layout.projectDirectory.dir("build/plugin-https"))
}
