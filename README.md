# Jakoi

**A Linux package manager with less middlemen.**

Jakoi is a package manager for Linux that aims to bring software developers and Linux users closer together by allowing developers to distribute their software directly, without relying on third-party package maintainers to repackage their applications.

The goal is simple : **developers package their software once, host it themselves, and make it discoverable across Linux distributions through Jakoi.**

> **Project status: Under development**
>
> Jakoi is not yet ready for public installation. Only the `add` command has been implemented so far, and it still requires further testing and refinement.

## Why Jakoi ?

Linux distributions traditionally distribute software through their own package repositories. While this ecosystem works well, it often introduces an additional layer between software developers and end users.

For example, when installing Visual Studio Code through a distribution's package manager, users may be relying on packages maintained and distributed through a repository rather than downloading the software directly from Microsoft.

This creates an additional dependency on third-party maintainers for packaging and distribution.

Jakoi explores a different approach.

Instead of relying on distribution-specific maintainers to repackage software, developers and companies can publish their own packages, host their own binaries, and register them with the Jakoi package discovery network.

Users can then install software directly from its publisher.

## How does it work?

Jakoi uses a centralized package discovery server while keeping the actual software artifacts hosted by their respective publishers.

The centralized server does not host application binaries. Its primary responsibility is to map package identifiers to their metadata and download locations.

For example, Microsoft could register:

`@microsoft/vscode`

The registration would contain information such as:

- Package name and publisher
- Available versions
- Download links
- Supported architectures
- SHA-256 checksums
- Package requirements

When a user runs:

```bash
jakoi add @microsoft/vscode
```

Jakoi contacts its discovery server, retrieves the package metadata, downloads the artifact from Microsoft's hosting infrastructure, verifies its checksum, and installs it.

The publisher retains control over hosting and maintaining the actual software binaries.

### Distribution model

```text
             Software Publisher
                    |
                    | Hosts binaries
                    v
           Publisher's Infrastructure
                    |
                    | Registers package
                    v
             Jakoi Discovery Server
                    |
                    | Resolves package ID
                    v
                Jakoi Client
                    |
                    | Downloads artifact
                    v
             Publisher's Server
                    |
                    | Installs package
                    v
                Linux User
```

This approach aims to reduce the number of intermediaries involved in software distribution.

## Key ideas

- **Publisher-controlled distribution:** Developers and companies host and maintain their own software artifacts.
- **Centralized discovery, decentralized hosting:** Jakoi's central server handles package discovery and metadata, while publishers host the binaries.
- **Cross-distribution approach:** A common packaging and distribution mechanism intended to work across different Linux distributions.
- **Package integrity:** SHA-256 checksum verification helps detect artifacts that do not match the publisher-provided metadata.
- **Version management:** Packages can be installed and managed using explicit version identifiers and installing multiple versions of the same package is allowed.
- **Publisher namespaces:** Every package belongs to a publisher namespace, such as `@microsoft/vscode`.

## Package identifiers

Jakoi uses a publisher-based package identification system.

The general format is:

```text
@publisher/package#version
```

Examples:

```text
@microsoft/vscode
@google/chrome#100.2
@brave/browser#1.0.0
```

The version can be omitted or specified according to the package resolution supported by Jakoi.

## Commands

The currently implemented command is:

### Add

Install a package:

```bash
jakoi add @publisher/package
```

Install a specific version:

```bash
jakoi add @publisher/package#1.0.0
```

**Note:** The `add` command is still under development. Other commands are planned but have not yet been implemented.

## Project status

Jakoi is actively being developed. Its initial implementation focuses on package discovery, dependency resolution, parallel downloads, checksum verification, extraction, and package installation.

Planned areas of development include:

- Package removal
- Package listing
- Version activation and switching
- Improved dependency management
- Better installation and recovery mechanisms
- Publisher registration and package discovery infrastructure

Features and implementation details may change as development progresses.

## What does Jakoi mean?

**Jakoi (জাকৈ)** is an Assamese word for a traditional fishing gear used in Assam.

The name reflects the project's Assamese roots. Just as a jakoi is a tool used to gather fish, Jakoi aims to provide a tool for discovering and bringing software to Linux users.

## Contributing

Jakoi is still in its early stages. Contributions, suggestions, and discussions are welcome as the project develops.

If you are interested in the idea, keep an eye on the repository for future updates.

---

**Jakoi — Bringing software publishers closer to Linux users.**