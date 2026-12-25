# opsfetch

**neofetch for GitOps and homelab repositories.** Run it in a repo and see its whole ops stack at a glance: Kubernetes, Flux, ArgoCD, Helm, Terraform, Ansible, GitHub Actions, Docker and Git.

![opsfetch in an example homelab repository](docs/overview.png)

It only reads files. No cluster, no network and no setup needed.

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
```

Every technology has its own view and logo:

![The eight logos](docs/logos.png)

| Command | Shows |
| --- | --- |
| `opsfetch kubernetes` (`k8s`) | resource kinds, namespaces, CPU and memory requests, storage, custom kinds, images |
| `opsfetch terraform` (`tf`) | files, modules, providers |
| `opsfetch ansible` | roles, playbooks, task files |
| `opsfetch github-actions` (`gha`) | workflows, CodeQL, secret scanning |
| `opsfetch docker` | Dockerfiles, base images, compose images |
| `opsfetch gitops` (`flux`, `argocd`, `argo`) | Flux and ArgoCD resources, Helm charts |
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

## How it counts

- Files that git ignores are left out, and so are `.terraform` and `node_modules`.
- Requests and storage are the sums of what the manifests say. Replicas are not multiplied, and init containers do not count.
- Helm templates count as resources, but their values are not known without Helm, so they add nothing to the sums.
- `kustomization.yaml` files do not count as resources, because they never reach the cluster.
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
```

The logos are drawn in [`art/build.py`](art/build.py) and stored as pixel maps in `src/art_data.rs`. opsfetch turns them into block characters and adds the gradients when it prints them. Terminals without 24-bit colour get the nearest of the 256 standard colours.

## License

[MIT](LICENSE). The technology logos belong to their owners; the versions here are redrawn for the terminal.
