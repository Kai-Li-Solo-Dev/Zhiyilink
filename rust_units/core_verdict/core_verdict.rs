use std::default::Default;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerdictKind {
    Clean,
    Suspect,
    Orphan,
    Lost,
    Undecided,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub spec_id: String,
    pub kind: VerdictKind,
    pub reason: String,
    pub rule_id: String,
    pub detail_targets: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    OwnOutputLeaked(Vec<String>),
    RuleProvenanceMismatch,
    CoverageMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetRecord {
    pub target_id: String,
    pub uri: String,
    pub kind: String,
    pub fingerprint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkRecord {
    pub spec_id: String,
    pub spec_uri: String,
    pub status: String,
    pub rule_id: Option<String>,
    pub spec_hash: Option<String>,
    pub targets: Vec<TargetRecord>,
    pub missing_refs: Vec<String>,
    pub unresolved_refs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coverage {
    pub total_walked_files: usize,
    pub scanned_files: Vec<String>,
    pub ignored_other_files: Vec<String>,
    pub excluded_files: Vec<String>,
    pub unreadable_files: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub rule_provenance: String,
    pub links: Vec<LinkRecord>,
    pub present_targets: Vec<String>,
    pub unreadable_targets: Vec<String>,
    pub coverage: Coverage,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Summary {
    pub clean: usize,
    pub suspect: usize,
    pub orphan: usize,
    pub lost: usize,
    pub undecided: usize,
    pub added: usize,
    pub unlinked_specs: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckOutput {
    pub exit_code: i32,
    pub summary: Summary,
    pub added: Vec<String>,
    pub findings: Vec<Verdict>,
}

pub fn sorted_unique(items: &[String]) -> Vec<String> {
    let mut v = items.to_vec();
    v.sort();
    v.dedup();
    v
}

pub fn is_valid_fingerprint(fp: Option<&str>) -> bool {
    match fp {
        Some(s) => s.len() == 12 && s.bytes().all(|b| b.is_ascii_hexdigit()),
        None => false,
    }
}

pub fn is_own_output_path(path: &str) -> bool {
    path == ".zhiyilink.json" || path.ends_with("/.zhiyilink.json")
}

pub fn check_baseline_proof(old: &LinkRecord) -> Option<Verdict> {
    if old.status != "linked"
        || !is_valid_fingerprint(old.spec_hash.as_deref())
        || old.targets.is_empty()
        || !old.missing_refs.is_empty()
        || !old.unresolved_refs.is_empty()
    {
        return Some(Verdict {
            spec_id: old.spec_id.clone(),
            kind: VerdictKind::Undecided,
            reason: "invalid_baseline_proof".to_string(),
            rule_id: "core.v1.proof_check".to_string(),
            detail_targets: vec![],
        });
    }

    if old
        .targets
        .iter()
        .any(|t| !is_valid_fingerprint(t.fingerprint.as_deref()))
    {
        return Some(Verdict {
            spec_id: old.spec_id.clone(),
            kind: VerdictKind::Undecided,
            reason: "missing_baseline_target_fingerprint".to_string(),
            rule_id: "core.v1.proof_check".to_string(),
            detail_targets: vec![],
        });
    }

    None
}

pub fn check_unreadable(old: &LinkRecord, unreadable_targets: &[String]) -> Option<Verdict> {
    let hits = sorted_unique(&old.targets.iter().filter(|t| unreadable_targets.contains(&t.target_id) || unreadable_targets.contains(&t.uri)).map(|t| t.target_id.clone()).collect::<Vec<_>>());
    if unreadable_targets.contains(&old.spec_id) || unreadable_targets.contains(&old.spec_uri) || !hits.is_empty() {
        Some(Verdict {
            spec_id: old.spec_id.clone(),
            kind: VerdictKind::Undecided,
            reason: "unreadable_endpoint".to_string(),
            rule_id: "core.v1.readability".to_string(),
            detail_targets: hits,
        })
    } else {
        None
    }
}

pub fn check_orphan(old: &LinkRecord, cur: Option<&LinkRecord>, present_targets: &[String]) -> Option<Verdict> {
    let missing = sorted_unique(&old.targets.iter().filter(|t| !present_targets.contains(&t.target_id)).map(|t| t.target_id.clone()).collect::<Vec<_>>());
    let sel: Option<(&str, Vec<String>)> = match (cur, missing.is_empty()) {
        (None, false) => Some(("orphan_both", missing.clone())),
        (None, true) => Some(("orphan_spec", vec![])),
        (Some(_), false) => Some(("orphan_target", missing.clone())),
        (Some(c), true) if !c.missing_refs.is_empty() => Some(("orphan_missing_ref", sorted_unique(&c.missing_refs))),
        _ => None,
    };
    sel.map(|(reason, detail)| Verdict {
        spec_id: old.spec_id.clone(),
        kind: VerdictKind::Orphan,
        reason: reason.to_string(),
        rule_id: "core.v1.existence".to_string(),
        detail_targets: detail,
    })
}

pub fn check_continuity(old: &LinkRecord, cur: &LinkRecord) -> Option<Verdict> {
    if cur.status != "linked" {
        return Some(Verdict {
            spec_id: old.spec_id.clone(),
            kind: VerdictKind::Lost,
            reason: format!("status_changed:{}->{}", old.status, cur.status),
            rule_id: "core.v1.link_continuity".to_string(),
            detail_targets: vec![],
        });
    }
    let a = sorted_unique(&old.targets.iter().map(|t| t.target_id.clone()).collect::<Vec<_>>());
    let b = sorted_unique(&cur.targets.iter().map(|t| t.target_id.clone()).collect::<Vec<_>>());
    if a != b {
        let diff = sorted_unique(&a.iter().filter(|x| !b.contains(x)).chain(b.iter().filter(|x| !a.contains(x))).cloned().collect::<Vec<_>>());
        return Some(Verdict {
            spec_id: old.spec_id.clone(),
            kind: VerdictKind::Lost,
            reason: "target_set_changed".to_string(),
            rule_id: "core.v1.link_continuity".to_string(),
            detail_targets: diff,
        });
    }
    None
}

pub fn check_fingerprints(old: &LinkRecord, cur: &LinkRecord) -> Verdict {
    let invalid = !is_valid_fingerprint(cur.spec_hash.as_deref()) || cur.targets.iter().any(|t| !is_valid_fingerprint(t.fingerprint.as_deref()));
    let changed = sorted_unique(&cur.targets.iter().filter(|ct| old.targets.iter().find(|ot| ot.target_id == ct.target_id).map_or(true, |ot| ot.fingerprint != ct.fingerprint)).map(|ct| ct.target_id.clone()).collect::<Vec<_>>());
    let spec_changed = cur.spec_hash != old.spec_hash;
    let (kind, reason, rule_id, detail): (VerdictKind, &str, &str, Vec<String>) = if !cur.unresolved_refs.is_empty() {
        (VerdictKind::Undecided, "unresolved_ref", "core.v1.resolution", sorted_unique(&cur.unresolved_refs))
    } else if invalid {
        (VerdictKind::Undecided, "missing_current_fingerprint", "core.v1.proof_check", vec![])
    } else {
        match (spec_changed, !changed.is_empty()) {
            (true, true) => (VerdictKind::Suspect, "suspect_both", "core.v1.fingerprint", changed),
            (true, false) => (VerdictKind::Suspect, "suspect_spec", "core.v1.fingerprint", vec![]),
            (false, true) => (VerdictKind::Suspect, "suspect_target", "core.v1.fingerprint", changed),
            (false, false) => (VerdictKind::Clean, "proven_clean", "core.v1.proven_clean", vec![]),
        }
    };
    Verdict {
        spec_id: cur.spec_id.clone(),
        kind,
        reason: reason.to_string(),
        rule_id: rule_id.to_string(),
        detail_targets: detail,
    }
}

pub fn decide_link(old: LinkRecord, cur: Option<LinkRecord>, present_targets: &[String], unreadable_targets: &[String]) -> Verdict {
    if let Some(v) = check_baseline_proof(&old) {
        return v;
    }
    if let Some(v) = check_unreadable(&old, unreadable_targets) {
        return v;
    }
    if let Some(v) = check_orphan(&old, cur.as_ref(), present_targets) {
        return v;
    }
    let c = match cur {
        Some(c) => c,
        None => {
            return Verdict {
                spec_id: old.spec_id.clone(),
                kind: VerdictKind::Undecided,
                reason: "missing_current_record".to_string(),
                rule_id: "core.v1.link_continuity".to_string(),
                detail_targets: Vec::new(),
            }
        }
    };
    if let Some(v) = check_continuity(&old, &c) {
        return v;
    }
    check_fingerprints(&old, &c)
}

pub fn compute_added(baseline_links: &[LinkRecord], current_links: &[LinkRecord]) -> Vec<String> {
    let base: Vec<&str> = baseline_links.iter().filter(|l| l.status == "linked").map(|l| l.spec_id.as_str()).collect();
    let cur: Vec<String> = current_links.iter().filter(|l| l.status == "linked" && !base.contains(&l.spec_id.as_str())).map(|l| l.spec_id.clone()).collect();
    sorted_unique(&cur)
}

pub fn check_pre_gates(baseline: &Snapshot, current: &Snapshot) -> Result<(), CoreError> {
    let leaked = sorted_unique(&current.coverage.scanned_files.iter().filter(|p| is_own_output_path(p)).cloned().collect::<Vec<_>>());
    if !leaked.is_empty() {
        return Err(CoreError::OwnOutputLeaked(leaked));
    }
    if baseline.rule_provenance != current.rule_provenance {
        return Err(CoreError::RuleProvenanceMismatch);
    }
    let c = &current.coverage;
    if c.scanned_files.len() + c.ignored_other_files.len() + c.excluded_files.len() + c.unreadable_files.len() != c.total_walked_files {
        return Err(CoreError::CoverageMismatch);
    }
    Ok(())
}

pub fn core_check(baseline: Snapshot, current: Snapshot) -> Result<CheckOutput, CoreError> {
    check_pre_gates(&baseline, &current)?;
    let mut summary = Summary::default();
    let mut findings: Vec<Verdict> = Vec::new();
    for old in &baseline.links {
        if old.status != "linked" {
            continue;
        }
        let cur = current.links.iter().find(|l| l.spec_id == old.spec_id).cloned();
        let v = decide_link(old.clone(), cur, &current.present_targets, &current.unreadable_targets);
        match &v.kind {
            VerdictKind::Clean => summary.clean += 1,
            VerdictKind::Suspect => summary.suspect += 1,
            VerdictKind::Orphan => summary.orphan += 1,
            VerdictKind::Lost => summary.lost += 1,
            VerdictKind::Undecided => summary.undecided += 1,
        }
        if v.kind != VerdictKind::Clean {
            findings.push(v);
        }
    }
    findings.sort_by(|a, b| a.spec_id.cmp(&b.spec_id));
    let added = compute_added(&baseline.links, &current.links);
    summary.added = added.len();
    summary.unlinked_specs = current.links.iter().filter(|l| l.status == "unlinked").count();
    let exit_code = i32::from(!findings.is_empty());
    Ok(CheckOutput { exit_code, summary, added, findings })
}
