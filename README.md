# opsfetch

**neofetch for your system, your repositories and their ops stack.** One tool for four questions:

- `opsfetch` – which ops stack is in this repository? Kubernetes, Flux, ArgoCD, Helm, Terraform, Ansible, GitHub Actions, Docker and Git.
- `opsfetch os` – which machine is this? Like neofetch.
- `opsfetch pc` – what is in this computer?
- `opsfetch repo` – what kind of project is this? Like onefetch.

![opsfetch in an example homelab repository](docs/overview.png)

No cluster, no network and no setup needed.

## Install

With [Rust](https://rustup.rs) 1.88 or newer:

```bash
cargo install --locked --git https://github.com/traxxo/opsfetch
```

## Use

```bash
opsfetch                     # the repository you are in
opsfetch --path ~/homelab    # another one
opsfetch k8s                 # one technology in detail
opsfetch os                  # this machine
opsfetch pc                  # its hardware
opsfetch repo                # languages, authors, license and history
```

Where there is no ops stack, plain `opsfetch` shows the repository instead, and outside of a repository or in your home folder it shows the machine. So it also works as a greeting in your shell. With `--json` it always prints the ops stack.

### This machine

`opsfetch os` shows the system, kernel, uptime, packages, shell, terminal, processor, graphics, memory, disk, displays, battery and desktop. What it cannot find is left out. There are logos for Arch, Debian, Ubuntu, Fedora, NixOS, Alpine, Manjaro and macOS. Other distributions get the logo of the one they are based on, or a penguin.

It knows Linux and macOS. On Windows it only shows the little that it finds.

![opsfetch os with invented values](docs/os.png)

### Its hardware

`opsfetch pc` shows the mainboard and BIOS, processor, graphics with its memory, memory modules, drives, displays and network cards, with temperatures where there is a sensor. It needs no root and leaves out serial numbers and hardware addresses. The memory modules need systemd 248 or newer. On macOS it only shows processor, graphics, memory and displays.

### This project

`opsfetch repo` always looks at the whole repository, also from a folder inside it. It shows the description, branch and commit, open changes, commits to push and pull, activity of the last twelve months, remote, newest tag, license, direct dependencies, age, authors and languages. There are logos for Rust, Python, Go, JavaScript, TypeScript and C/C++.

![opsfetch repo in its own repository](docs/repo.png)

### One technology

Every technology has its own view and logo:

![All logos of opsfetch](docs/logos.png)

| Command | Shows |
| --- | --- |
| `opsfetch kubernetes` (`k8s`) | resource kinds, namespaces, CPU and memory requests, storage, custom kinds, images |
| `opsfetch terraform` (`tf`) | files, modules, providers |
| `opsfetch ansible` | roles, playbooks, task files |
| `opsfetch github-actions` (`gha`) | workflows, CodeQL, secret scanning |
| `opsfetch docker` | Dockerfiles, base images, compose images |
| `opsfetch gitops` (`flux`, `argocd`, `argo`) | Flux and ArgoCD, releases and workloads with their versions, host names, how secrets are kept |
| `opsfetch git` | branch, last commit, size of the history, number of commits |

### Options

| Option | Effect |
| --- | --- |
| `-p`, `--path <PATH>` | folder to scan, default is the current one |
| `--json` | print everything as JSON, also for a single technology |
| `--minimal` | one column without the logo; automatic below 90 columns |
| `--no-color` | plain text; automatic in a pipe or with `NO_COLOR` set |
| `--watch` | scan again every 5 seconds, or every `--interval <SECONDS>` |
| `--live` | also ask your cluster, see below |

### Live cluster

`opsfetch --live` adds the state of the cluster in your current kubeconfig context to the full scan: how many nodes are ready, and which pods crash or wait. It only lists nodes and pods and changes nothing. Without `--live`, opsfetch never contacts a cluster.

With `--json`, the output then holds the context name, the address of the cluster and the names of nodes and pods. Look at it before you share it.

### Before you share the output

`opsfetch os` holds your user name and the name of your machine, `opsfetch repo` the names of the authors, and `opsfetch gitops` the host names of your services. Mail addresses are never shown, and a user name or token in the remote address is removed.

## How it counts

- Files that git ignores are left out, and so are `.terraform`, `node_modules` and other git worktrees inside the repository.
- Requests and storage are the sums of what the manifests say. Replicas are not multiplied, and init containers do not count.
- Helm templates count as resources, but their values are not known without Helm, so they add nothing to the sums.
- `kustomization.yaml` files do not count as resources, because they never reach the cluster.
- Languages are lines that are not blank, comments included. Markdown, JSON and TOML do not count, and neither do lock files and minified files.
- Authors with the same mail address or the same name are one person. A `.mailmap` is respected.
- Dependencies are the direct ones in the `Cargo.toml`, `package.json`, `go.mod`, `pyproject.toml` or `requirements.txt` at the top of the repository.
- Commits to push and pull are as of the last `git fetch`, because opsfetch does not use the network.
- The version of a workload is the tag of its first image.
- Displays show their native resolution, not the current one.
- Secret scanning means that a workflow uses gitleaks, TruffleHog, ggshield or detect-secrets.

## Configuration

Optional, in `~/.config/opsfetch/config.toml`. These are the defaults:

```toml
[display]
minimal = false
no_color = false

# Parts of the full scan
[sections]
kubernetes = true
gitops = true
iac = true
cicd = true
containers = true
loc = true
```

## Development

```bash
cargo test                  # runs opsfetch on tests/fixtures/homelab
cargo clippy --all-targets
python3 art/build.py        # redraw the logos, needs rsvg-convert and Pillow
python3 art/picture.py      # terminal output as a picture, see the top of the file
```

The logos are drawn in [`art/build.py`](art/build.py) and stored as pixel maps in `src/art_data.rs`. opsfetch turns them into block characters and adds the gradients when it prints them. Terminals without 24-bit colour get the nearest of the 256 standard colours.

## License

[MIT](LICENSE). The technology logos belong to their owners; the versions here are redrawn for the terminal.
