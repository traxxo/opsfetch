//! Everything that comes from git itself.

use super::{Author, Changes, History, Upstream};
use crate::git::repo::format_age;
use gix::bstr::ByteSlice;
use gix::dir::entry::Kind;
use gix::status::{index_worktree, UntrackedFiles, Item};
use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn collect(repo: &gix::Repository) -> History {
    let mut history = History { is_shallow: repo.is_shallow(), ..History::default() };
    let Ok(head) = repo.head_commit() else { return history };
    let Ok(walk) = head.ancestors().all() else { return history };
    let mailmap  = repo.open_mailmap();

    // By address, as people change how they write their name. The newest name wins.
    let mut authors: HashMap<String, Author> = HashMap::new();
    let mut oldest = i64::MAX;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    for commit in walk.flatten() {
        history.commit_count += 1;
        let Ok(commit) = commit.object() else { continue };
        if let Ok(time) = commit.time() {
            oldest = oldest.min(time.seconds);
            if let Some(month) = month_slot(now - time.seconds) {
                history.activity[month] += 1;
            }
        }
        if let Ok(author) = commit.author() {
            let author = mailmap.resolve(author);
            authors.entry(author.email.to_str_lossy().to_lowercase())
                .or_insert_with(|| Author { name: author.name.to_str_lossy().into_owned(), commits: 0 })
                .commits += 1;
        }
    }

    history.authors = merge_names(authors.into_values());
    history.authors.sort_by(|a, b| b.commits.cmp(&a.commits).then_with(|| a.name.cmp(&b.name)));
    history.last_commit_relative = head.time().ok().and_then(|t| format_age(t.seconds));
    // The true start is unknown in a shallow clone
    if oldest != i64::MAX && !history.is_shallow {
        history.first_commit_relative = format_age(oldest);
    }
    history
}

/// Place in the list of the last twelve months for a commit of this age.
fn month_slot(age: i64) -> Option<usize> {
    // The average length of a month
    let months = usize::try_from(age.max(0) / 2_629_746).ok()?;
    11usize.checked_sub(months)
}

/// How far the current branch and the one it follows are apart.
pub fn upstream(repo: &gix::Repository) -> Option<Upstream> {
    let branch   = repo.head_name().ok()??;
    let tracking = repo.branch_remote_tracking_ref_name(branch.as_ref(), gix::remote::Direction::Fetch)?.ok()?;
    let theirs   = repo.find_reference(tracking.as_ref()).ok()?.peel_to_id_in_place().ok()?.detach();
    let ours     = repo.head_id().ok()?.detach();
    let name     = tracking.shorten().to_string();
    if ours == theirs {
        return Some(Upstream { name, ahead: 0, behind: 0 });
    }
    let commits = |id: gix::ObjectId| -> Option<HashSet<gix::ObjectId>> {
        Some(repo.rev_walk([id]).all().ok()?.flatten().map(|commit| commit.id).collect())
    };
    let (ours, theirs) = (commits(ours)?, commits(theirs)?);
    Some(Upstream { name, ahead: ours.difference(&theirs).count(), behind: theirs.difference(&ours).count() })
}

/// One person often commits with several addresses, so equal names count together.
fn merge_names(authors: impl Iterator<Item = Author>) -> Vec<Author> {
    let mut by_name: HashMap<String, u64> = HashMap::new();
    for author in authors {
        *by_name.entry(author.name).or_default() += author.commits;
    }
    by_name.into_iter().map(|(name, commits)| Author { name, commits }).collect()
}

/// Address of the remote, without a user name or token that may be part of it.
pub fn remote_url(repo: &gix::Repository) -> Option<String> {
    let remote = repo.find_default_remote(gix::remote::Direction::Fetch)?.ok()?;
    Some(without_secrets(remote.url(gix::remote::Direction::Fetch)?.clone()))
}

fn without_secrets(mut url: gix::Url) -> String {
    url.set_password(None);
    // For ssh the user is part of the address: git@github.com
    if url.scheme != gix::url::Scheme::Ssh {
        url.set_user(None);
    }
    url.to_bstring().to_string()
}

pub fn newest_tag(repo: &gix::Repository) -> Option<String> {
    repo.references().ok()?.tags().ok()?
        .flatten()
        .filter_map(|mut tag| {
            let time = tag.peel_to_commit().ok()?.time().ok()?.seconds;
            let name = tag.name().shorten().to_string();
            Some((time, version_key(&name), name))
        })
        .max()
        .map(|(_, _, name)| name)
}

/// The numbers in a tag, so that v1.10 comes after v1.9 on the same commit.
fn version_key(tag: &str) -> Vec<u64> {
    tag.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect()
}

pub fn count_branches(repo: &gix::Repository) -> usize {
    repo.references().ok().and_then(|refs| Some(refs.local_branches().ok()?.flatten().count())).unwrap_or(0)
}

pub fn count_tags(repo: &gix::Repository) -> usize {
    repo.references().ok().and_then(|refs| Some(refs.tags().ok()?.flatten().count())).unwrap_or(0)
}

pub fn changes(repo: &gix::Repository) -> Option<Changes> {
    // Single files, as folders can also hold ignored files or other worktrees
    let items = repo.status(gix::progress::Discard).ok()?
        .untracked_files(UntrackedFiles::Files)
        .into_iter(None).ok()?;
    let mut changes = Changes::default();
    for item in items {
        match item.ok()? {
            Item::TreeIndex(_) => changes.staged += 1,
            Item::IndexWorktree(item) if item.summary().is_none() => {}
            Item::IndexWorktree(index_worktree::Item::DirectoryContents { entry, .. }) => {
                if matches!(entry.disk_kind, Some(Kind::File | Kind::Symlink)) {
                    changes.untracked += 1;
                }
            }
            Item::IndexWorktree(_) => changes.modified += 1,
        }
    }
    Some(changes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_addresses_lose_their_secrets() {
        let clean = |url: &str| without_secrets(gix::url::parse(url.into()).unwrap());
        assert_eq!(clean("https://me:token@example.org/a/b.git"), "https://example.org/a/b.git");
        assert_eq!(clean("https://token@example.org/a/b"), "https://example.org/a/b");
        assert_eq!(clean("git@example.org:a/b.git"), "git@example.org:a/b.git");
        assert_eq!(clean("ssh://git:secret@example.org/a/b"), "ssh://git@example.org/a/b");
    }

    #[test]
    fn one_person_with_two_addresses() {
        let author = |name: &str, commits| Author { name: name.to_string(), commits };
        let mut merged = merge_names([author("ann", 2), author("ben", 1), author("ann", 3)].into_iter());
        merged.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(merged.iter().map(|a| a.commits).collect::<Vec<_>>(), [5, 1]);
    }

    #[test]
    fn months() {
        let day = 86_400;
        assert_eq!(month_slot(0), Some(11));
        assert_eq!(month_slot(-5), Some(11));
        assert_eq!(month_slot(45 * day), Some(10));
        assert_eq!(month_slot(364 * day), Some(0));
        assert_eq!(month_slot(400 * day), None);
    }

    #[test]
    fn tags_sort_by_number() {
        assert!(version_key("v1.10.0") > version_key("v1.9.9"));
    }
}
