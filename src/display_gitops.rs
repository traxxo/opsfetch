use crate::{
    art::Logo,
    display::{dim_line, hdr, RenderOpts},
    frame::{add_blocks, lines, paint, Block, EDGES},
    gitops::GitOpsInfo,
};

/// Lines per list
const LIST_CAP: usize = 8;

/// Lines for host names, which stand side by side
const HOST_LINES: usize = 4;

pub(crate) fn build_gitops_info(info: &GitOpsInfo, logo: &Logo, opts: &RenderOpts) -> Vec<String> {
    let uc    = opts.color;
    let title = |text: &str| hdr(text, uc, logo.main_color());
    let mut v = vec![title("GitOps")];

    if info.flux.is_none() && info.argocd.is_none() && info.helm_charts.is_empty() {
        v.push(dim_line("Not detected in this repository", uc));
        v.push(dim_line("Tip: opsfetch looks for Flux CD (toolkit.fluxcd.io) and", uc));
        v.push(dim_line("ArgoCD (argoproj.io) resources in YAML files", uc));
        return v;
    }

    let mut blocks: Vec<Block> = Vec::new();
    if let Some(flux) = &info.flux {
        let sources: Vec<String> = [
            (flux.git_repositories, "Git"), (flux.helm_repositories, "Helm"), (flux.oci_repositories, "OCI"),
        ].iter().filter(|(n, _)| *n > 0).map(|(n, kind)| format!("{n} {kind}")).collect();
        blocks.push((title("Flux CD"), lines(vec![
            ("Kustomize", Some(flux.kustomizations.to_string())),
            ("Helm",      Some(flux.helm_releases.to_string())),
            ("Sources",   Some(sources.join(" · ")).filter(|s| !s.is_empty())),
        ], logo, opts)));
    }
    if let Some(argo) = &info.argocd {
        blocks.push((title("ArgoCD"), lines(vec![
            ("Apps",      Some(argo.applications.to_string())),
            ("App Sets",  (argo.application_sets > 0).then(|| argo.application_sets.to_string())),
            ("Auto-Sync", (argo.applications > 0).then(|| format!("{} of {}", argo.auto_sync_count, argo.applications))),
        ], logo, opts)));
    }

    let releases: Vec<(&str, String)> = info.releases.iter().map(|release| {
        // The chart often has the name of the release
        let chart = release.chart.as_deref().filter(|chart| *chart != release.name);
        let parts: Vec<&str> = [release.version.as_deref(), chart].into_iter().flatten().collect();
        (release.name.as_str(), parts.join(" · "))
    }).collect();
    let workloads: Vec<(&str, String)> = info.workloads.iter().map(|w| (w.name.as_str(), w.version.clone())).collect();
    let charts:    Vec<(&str, String)> = info.helm_charts.iter().map(|c| (c.name.as_str(), c.version.clone())).collect();
    for (name, list) in [("Releases", releases), ("Workloads", workloads), ("Own Charts", charts)] {
        blocks.push((title(&format!("{name} ({})", list.len())), table(&list, logo, opts)));
    }

    let hosts: Vec<&str> = info.hosts.iter().map(String::as_str).collect();
    let width = opts.text_width(logo).saturating_sub(EDGES);
    blocks.push((title(&format!("Hosts ({})", hosts.len())), wrap(&hosts, width.min(60), uc)));
    blocks.push((title("Secrets"), table(
        &info.secrets.iter().map(|(tool, count)| (*tool, count.to_string())).collect::<Vec<_>>(), logo, opts,
    )));
    add_blocks(&mut v, blocks, logo, opts);
    v
}

/// Names and values in two columns.
fn table(list: &[(&str, String)], logo: &Logo, opts: &RenderOpts) -> Vec<String> {
    // One more line is no longer than the note about it
    let shown = if list.len() > LIST_CAP + 1 { &list[..LIST_CAP] } else { list };
    let width = shown.iter().map(|(name, _)| name.chars().count()).max().unwrap_or(0);
    let mut v: Vec<String> = shown.iter()
        .map(|(name, value)| format!("{}  {value}", paint(&format!("{name:width$}"), logo.main_rgb(), opts.color)).trim_end().to_string())
        .collect();
    if shown.len() < list.len() {
        v.push(dim_line(&format!("… and {} more", list.len() - shown.len()), opts.color));
    }
    v
}

/// Items side by side on a few lines.
fn wrap(items: &[&str], width: usize, uc: bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let full = v.len() == HOST_LINES;
        match v.last_mut() {
            Some(line) if line.chars().count() + 2 + item.chars().count() <= width => {
                line.push_str("  ");
                line.push_str(item);
            }
            _ if full => {
                v.push(dim_line(&format!("… and {} more", items.len() - i), uc));
                break;
            }
            _ => v.push(item.to_string()),
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_side_by_side() {
        assert_eq!(wrap(&["aa", "bb", "cc"], 6, false), ["aa  bb", "cc"]);
        let many = ["aaaa"; 7];
        assert_eq!(wrap(&many, 6, false).last().unwrap(), "… and 3 more");
    }

    #[test]
    fn long_tables_are_cut() {
        let list: Vec<(&str, String)> = (0..12).map(|i| ("app", i.to_string())).collect();
        let opts = RenderOpts { color: false, minimal: true, width: 80 };
        let rows = table(&list, &crate::art::LOGO_GITOPS, &opts);
        assert_eq!((rows.len(), rows[0].as_str(), rows[8].as_str()), (9, "app  0", "… and 4 more"));
        assert_eq!(table(&list[..9], &crate::art::LOGO_GITOPS, &opts).len(), 9);
    }
}
