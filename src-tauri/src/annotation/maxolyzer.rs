use std::{collections::{HashMap, HashSet}, path::PathBuf, sync::Arc};

use ontolius::{TermId, common::hpo::PHENOTYPIC_ABNORMALITY, ontology::{TaxonomyWalk, MetadataAware, OntologyTerms, csr::FullCsrOntology}, term::MinimalTerm};
use tauri_plugin_fs::FilePath;

use super::{annotation_qc::AnnotationQc, maxo_annotation_container::{HpoProgress, MaxoAnnotationContainer}, maxo_relation::MaxoRelation};
use super::analysis::{self, Analysis};
use super::coverage::{self, MaxoContext, MaxoCoverage};
use super::ontology_update::{self, TermIndex, UpdateReport};
use super::review::{self, QueueKind, ReviewQueue};
use crate::{annotation::maxo_annotation::MaxoAnnotation, dto::{qc_entry::QcReportEntry, status::StatusDto, term_dto::TermDto}, ontology::ontology_loader::{load_hpo_file, load_maxo_file}, settings::settings::Settings};


/// Count the current terms of the ontology itself: its root (e.g. MAXO:0000001) and everything
/// below it. This leaves out imported terms and relations such as "avoided food".
pub(super) fn count_terms(ontology: &FullCsrOntology, prefix: &str) -> usize {
    let Ok(root) = format!("{prefix}:0000001").parse::<TermId>() else {
        return 0;
    };
    let below: HashSet<&TermId> = ontology
        .iter_descendant_ids(&root)
        .filter(|tid| tid.prefix() == *prefix)
        .collect();
    below.len() + 1
}

/// Main structure to contain information about annotating HPO terms to MAxO "diagnostic" terms
#[derive(Default)]
pub struct Maxolyzer {
    settings: Settings,
    hpo: Option<Arc<FullCsrOntology>>,
    maxo: Option<Arc<FullCsrOntology>>,
    annotation_container: Option<MaxoAnnotationContainer>,
    hpo_auto_complete: Vec<String>,
    maxo_auto_complete: Vec<String>,
    unsaved_changes: bool,
}


impl Maxolyzer {
    pub fn new() -> Self {
        let settings = Settings::default();
        let hp_json = settings.get_hp_json_path().ok();
        let maxo_json = settings.get_maxo_json_path().ok();
        let annot_file = settings.get_annotation_file_path().ok();
        let mut maxolyzer = Self {
            settings: settings,
            hpo: None,
            maxo: None,
            annotation_container: None,
            hpo_auto_complete: vec![],
            maxo_auto_complete: vec![],
            unsaved_changes: false,
        };
        if let Some(hppath) = hp_json {
            if let Ok(hpo) = load_hpo_file(FilePath::Path(PathBuf::from(&hppath))) {
                    let hpo_arc = Arc::new(hpo);
                    maxolyzer.hpo = Some(hpo_arc.clone());
                    maxolyzer.initialize_hpo_autocomplete();
                    let _ = maxolyzer.settings.set_hp_json_path(&hppath);
            };
        };
        if let Some(mxpath) = maxo_json {
            if let Ok(maxo) = load_maxo_file(FilePath::Path(PathBuf::from(&mxpath))) {
                let maxo_arc = Arc::new(maxo);
                maxolyzer.maxo = Some(maxo_arc.clone());
                maxolyzer.initialize_maxo_autocomplete();
                let _ = maxolyzer.settings.set_maxo_json_path(&mxpath);
            }
        }
        if let Some(annotf) = annot_file {
            let file_path: FilePath = tauri_plugin_fs::FilePath::Path(PathBuf::from(&annotf));
            let _ = maxolyzer.load_annots(file_path);

        } else {
            eprintln!("Annotation file path not set");
        }
        return maxolyzer;
    }



    pub fn set_hpo(&mut self, hpo: Arc<FullCsrOntology>) {
        self.hpo = Some(hpo);
        self.initialize_hpo_autocomplete();
    }

    pub fn set_maxo(&mut self, maxo: Arc<FullCsrOntology>) {
        self.maxo = Some(maxo);
        self.initialize_maxo_autocomplete();
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.unsaved_changes
    }

    pub fn load_annots(&mut self, file: FilePath ) -> Result<(), String> {
        if self.unsaved_changes {
            return Err("Save your changes before loading another file".to_string());
        }
        let path_option = file.as_path();
        let path: PathBuf = path_option
        .map(|p| p.to_path_buf())
        .ok_or_else(|| {
            let err = format!("Failed to convert {} to a valid path", file.to_string());
            eprintln!("CRITICAL: {}", err);
            err
        })?;
        let omit_path = Settings::get_omit_file_path()?;

        let maxo_annot_cont = MaxoAnnotationContainer::from_paths(&path, &omit_path)?;
        self.annotation_container = Some(maxo_annot_cont);
        self.settings.set_annotation_path(&file.to_string())?;
        Ok(())
    }

        /// string like "HP:0001234 - Label"
        /// Get first parent if there are multiple, the user can reject if needed.
    pub fn get_hpo_parent(&self, current: String) -> Result<String, String> {
        let hpo_id = current.split(" - ").next().unwrap_or(&current).to_string();
        let tid: TermId = hpo_id.parse().map_err(|_| format!("Could not parse {}", current))?;
        if let Some(hp) = &self.hpo {
            for t in hp.iter_parent_ids(&tid) {
                if let Some(term) = hp.term_by_id(t) {
                    let label = term.name();
                    let id = t.to_string();
                    return Ok(format!("{} - {}", id, label));
                }
            }
        }
        Err("Could not extract parent term".to_string())
    }


    fn initialize_hpo_autocomplete(&mut self) {
        // let phenotypic_abnormality: TermId = "HP:0000118".parse().unwrap();
        match &self.hpo {
            Some(hpo) => {
                self.hpo_auto_complete.clear();
                for tid in  hpo.iter_descendant_ids(&PHENOTYPIC_ABNORMALITY) {
                    match hpo.term_by_id(tid) {
                        Some(term) => {
                            let label = term.name();
                            let ac_string = format!("{tid} - {label}");
                            self.hpo_auto_complete.push(ac_string);

                        },
                        None => { eprintln!("Could not retrieve term for {}", tid); }
                    }
                }
            },
            None => { eprintln!("Could not init HPO - should never happen")},
        }
    }

    fn initialize_maxo_autocomplete(&mut self) {
        let diagnostic_procedure: TermId = "MAXO:0000003".parse().unwrap();
        match &self.maxo {
            Some(maxo) => {
                self.maxo_auto_complete.clear();
                for tid in  maxo.iter_descendant_ids(&diagnostic_procedure) {
                    match maxo.term_by_id(tid) {
                        Some(term) => {
                            let label = term.name();
                            let ac_string = format!("{tid} - {label}");
                            self.maxo_auto_complete.push(ac_string);
                        },
                        None => { eprintln!("Could not retrieve term for {}", tid); }
                    }
                }
            },
            None => { eprintln!("Could not init MAxO - should never happen")},
        }
    }

    pub fn get_hpo_autocomplete(&self) -> &Vec<String> {
        &self.hpo_auto_complete
    }
    pub fn get_maxo_autocomplete(&self) -> &Vec<String> {
        &self.maxo_auto_complete
    }

    pub fn hpo_n_terms(&self) -> usize {
        match &self.hpo {
            Some(hpo) => count_terms(hpo, "HP"),
            None => 0
        }
    }

    pub fn n_annotated_hpo_terms(&self) -> usize {
        match &self.annotation_container {
            Some(container) => container.annotated_hpo_count(),
            None => 0 as usize
        }
    }

    pub fn n_maxo_annotations(&self) -> usize {
        match &self.annotation_container {
            Some(container) => container.annotation_count(),
            None => 0 as usize
        }
    }

    pub  fn get_annots_for_hpo(&self, term_id: &str) -> Vec<MaxoAnnotation> {
        match &self.annotation_container {
            Some(container) => container.get_annots_for_hpo(term_id),
            None => vec![]
        }
    }

      pub  fn get_annots_for_maxo(&self, term_id: &str) -> Vec<MaxoAnnotation> {
        match &self.annotation_container {
            Some(container) => container.get_annots_for_maxo(term_id),
            None => vec![]
        }
    }

    /// return a matrix of strings for display in the table on the front end
    pub fn annotation_stats(&self) -> Vec<Vec<String>> {
        let mut rows: Vec<Vec<String>> = Vec::new();
        let n_hpo = self.hpo_n_terms();
        rows.push(vec!["HPO terms".to_string(), format!("{n_hpo}")]);
        let n_maxo_annots = self.n_maxo_annotations();
        rows.push(vec!["Diagnostic MAxO/HPO annotations".to_string(), format!("{n_maxo_annots}")]);
        let n_hpo_ann = self.n_annotated_hpo_terms();
        rows.push(vec!["Annotated HPOs".to_string(), format!("{n_hpo_ann}")]);
        if let Ok(annot_file) = self.settings.get_annotation_file_path() {
            rows.push(vec!["Annotation file".to_string(), annot_file.to_string()]);
        } else {
            rows.push(vec!["Annotation file".to_string(), "n/a".to_string()]);
        }
        let n_maxo = self.maxo_n_terms();
        rows.push(vec!["MAxO terms".to_string(), format!("{n_maxo}")]);
        rows
    }

    pub fn set_hp_json_path(&mut self, file: FilePath) -> Result<(), String> {
        let path_string = file.to_string();
        self.settings.set_hp_json_path(&path_string)
    }

    pub fn set_maxo_json_path(&mut self, file: FilePath) -> Result<(), String> {
        let path_string = file.to_string();
        self.settings.set_maxo_json_path(&path_string)
    }

      pub fn set_annotation_path(&mut self, file: FilePath) -> Result<(), String> {
        let path_string = file.to_string();
        self.settings.set_annotation_path(&path_string)
    }

    pub fn get_next_unannotated_hpo(&self) -> Result<String, String> {
        match &self.annotation_container {
            Some(container) => {
                match &self.hpo {
                    Some(hpo) => {
                        let hpo_clone = hpo.clone();
                        return container.get_next_unannotated_hpo(hpo_clone);
                    }
                    None => return Err(format!("HPO not initialized")),
                }
            },
            None => Ok("".to_string()),
        }
    }


    pub fn get_orcid(&self) -> String {
        match self.settings.get_orcid() {
            Ok(orc) => orc.to_string(),
            Err(_) => "n/a".to_string(),
        }
    }

    pub fn get_all_settings(&self) -> Result<HashMap<String, String>, String> {
        self.settings.get_all_settings()
    }

    pub fn get_status_dto(&self) -> Result<StatusDto, String> {
        let settings = &self.settings;
        let mut hp_version: Option<String> = None;
        if let Some(hpo) = &self.hpo {
            hp_version = Some(hpo.version().to_string());
        };
        let mut maxo_version: Option<String> = None;
        if let Some(maxo) = &self.maxo {
            maxo_version = Some(maxo.version().to_string());
        };
        let mut n_annots = 0;
        if let Some(anncont) = &self.annotation_container {
            n_annots = anncont.annotation_count();
        };
        let status = StatusDto {
            hpo_loaded: self.hpo.is_some(),
            hpo_json_path: settings.get_hp_json_path().ok(),
            hpo_version: hp_version,
            n_hpo_terms: self.hpo_n_terms(),
            maxo_loaded: self.maxo.is_some(),
            maxo_json_path: settings.get_maxo_json_path().ok(),
            maxo_version: maxo_version,
            n_maxo_terms: self.maxo_n_terms(),
            biocurator_orcid: settings.get_orcid().ok(),
            annots_loaded: self.annotation_container.is_some(),
            n_annots: n_annots,
            annots_path: settings.get_annotation_file_path().ok(),
        };
        Ok(status)
    }

    pub fn save_biocurator_orcid(&mut self, orcid: String) -> Result<(), String> {
        self.settings.save_biocurator_orcid(orcid)
    }

    pub fn submit_maxo_annotation(
        &mut self,
        hpo_string: String,
        maxo_string: String,
        relation: String,
        include_descendants: bool
    ) -> Result<(i32,i32), String> {
        let hpo_dto = TermDto::from_string(hpo_string)?;
        let hpo_id = hpo_dto.primary_id().clone();
        let maxo_dto= TermDto::from_string(maxo_string)?;
        let maxo_relation = MaxoRelation::from_string(&relation)?;
        let orcid = self.get_orcid();
        let container = match &mut self.annotation_container {
            Some(container) => container,
            None => return Err("Annotations not initialized".to_string()),
        };
        let hpo_clone = match &self.hpo {
            Some(hpo) => hpo.clone(),
            None => return Err("HPO not initialized".to_string()),
        };
        let mut hpo_dto_list: Vec<TermDto> = Vec::new();
        hpo_dto_list.push(hpo_dto);
        if include_descendants {
            for tid in hpo_clone.iter_descendant_ids(&hpo_id) {
                match hpo_clone.term_by_id(tid) {
                    Some(term) => {
                        hpo_dto_list.push(TermDto::new(tid, term.name()));
                        println!("include_descendants {}", term.name());
                    },
                    None => return Err(format!("Could not retrieve Term for {tid}")),
                }
            }
        }
        let mut annotations_tried = 0;
        let mut annotations_added = 0;
        for hpo_dto in hpo_dto_list {
            annotations_added += container.add_annotation(&hpo_dto, &maxo_dto, maxo_relation.clone(), &orcid);
            annotations_tried += 1;
        }
        if annotations_added > 0 {
            self.unsaved_changes = true;
        }
        Ok((annotations_added, annotations_tried))
    }

    pub fn delete_annotation(&mut self, annot: &MaxoAnnotation) -> Result<(), String> {
        let container = self.annotation_container.as_mut()
            .ok_or_else(|| "Annotations not initialized".to_string())?;
        if !container.remove_annotation(annot) {
            return Err(format!("Annotation not found: {annot}"));
        }
        self.unsaved_changes = true;
        Ok(())
    }

    /// The diagnostic terms directly above this one, as "id - label"
    pub fn get_maxo_parents(&self, maxo_id: &str) -> Result<Vec<String>, String> {
        let maxo = self.maxo.as_ref().ok_or("Load MAxO first")?;
        let tid: TermId = maxo_id.parse().map_err(|_| format!("Could not parse {maxo_id}"))?;
        let diagnostic_procedure: TermId = "MAXO:0000003".parse().map_err(|_| "Bad root id")?;
        let diagnostic: HashSet<&TermId> = maxo.iter_descendant_ids(&diagnostic_procedure).collect();
        let mut terms: Vec<(String, String)> = maxo.iter_parent_ids(&tid)
            .filter(|t| diagnostic.contains(*t))
            .filter_map(|t| maxo.term_by_id(t).map(|term| (term.name().to_string(), t.to_string())))
            .collect();
        terms.sort();
        Ok(terms.into_iter().map(|(label, id)| format!("{id} - {label}")).collect())
    }

    /// The more specific MAxO terms below this one, as "id - label"
    pub fn get_maxo_descendants(&self, maxo_id: &str) -> Result<Vec<String>, String> {
        let maxo = self.maxo.as_ref().ok_or("Load MAxO first")?;
        let tid: TermId = maxo_id.parse().map_err(|_| format!("Could not parse {maxo_id}"))?;
        let mut terms: Vec<(String, String)> = maxo.iter_descendant_ids(&tid)
            .filter_map(|t| maxo.term_by_id(t).map(|term| (term.name().to_string(), t.to_string())))
            .collect();
        terms.sort();
        Ok(terms.into_iter().map(|(label, id)| format!("{id} - {label}")).collect())
    }

    /// Replace the MAxO term of an annotation, optionally also for the HPO descendants
    /// that have the same MAxO term and relation
    pub fn replace_maxo_term(
        &mut self,
        annot: &MaxoAnnotation,
        new_maxo: String,
        include_descendants: bool,
    ) -> Result<usize, String> {
        let new_maxo = TermDto::from_string(new_maxo)?;
        let orcid = self.get_orcid();
        let mut hpo_ids = HashSet::from([annot.hpo_id().to_string()]);
        if include_descendants {
            let hpo = self.hpo.as_ref().ok_or("Load the HPO first")?;
            hpo_ids.extend(hpo.iter_descendant_ids(&annot.get_hpo_term_id()).map(|t| t.to_string()));
        }
        let container = self.annotation_container.as_mut()
            .ok_or_else(|| "Annotations not initialized".to_string())?;
        let n = container.replace_maxo(
            &hpo_ids, annot.maxo_id(), annot.get_relation(), &new_maxo, &orcid);
        if n == 0 {
            return Err(format!("Annotation not found: {annot}"));
        }
        self.unsaved_changes = true;
        Ok(n)
    }

    /// How much of the HPO still needs an annotation; None until HPO and annotations are loaded
    pub fn get_hpo_progress(&self) -> Option<HpoProgress> {
        let hpo = self.hpo.as_ref()?;
        let container = self.annotation_container.as_ref()?;
        Some(container.hpo_progress(hpo))
    }

    pub fn get_skipped_terms(&self) -> Vec<String> {
        self.annotation_container.as_ref()
            .map(|container| container.get_skipped_terms())
            .unwrap_or_default()
    }

    pub fn analyze_annotations(&self) -> Result<Analysis, String> {
        let hpo = self.hpo.as_ref().ok_or("Load the HPO first")?;
        let container = self.annotation_container.as_ref().ok_or("Load the annotations first")?;
        Ok(analysis::analyze(&container.get_sorted_annotations(), hpo))
    }

    pub fn maxo_coverage(&self) -> Result<Vec<MaxoCoverage>, String> {
        let maxo = self.maxo.as_ref().ok_or("Load MAxO first")?;
        let container = self.annotation_container.as_ref().ok_or("Load the annotations first")?;
        Ok(coverage::coverage(&container.get_sorted_annotations(), maxo))
    }

    pub fn maxo_context(&self, maxo_id: &str) -> Result<MaxoContext, String> {
        let maxo = self.maxo.as_ref().ok_or("Load MAxO first")?;
        let container = self.annotation_container.as_ref().ok_or("Load the annotations first")?;
        let tid: TermId = maxo_id.parse().map_err(|_| format!("Could not parse {maxo_id}"))?;
        coverage::context(&container.get_sorted_annotations(), maxo, &tid)
            .ok_or_else(|| format!("{maxo_id} is not in the loaded MAxO"))
    }

    pub fn review_queue(&self, kind: QueueKind) -> Result<ReviewQueue, String> {
        let hpo = self.hpo.as_ref().ok_or("Load the HPO first")?;
        let maxo = self.maxo.as_ref().ok_or("Load MAxO first")?;
        let container = self.annotation_container.as_ref().ok_or("Load the annotations first")?;
        Ok(review::review_queue(&container.get_sorted_annotations(), hpo, maxo, kind))
    }

    pub fn save_annotations(&mut self) -> Result<usize, String> {
        match &self.annotation_container {
            Some(container) => {
                let n_total_annots = container.annotation_count();
                container.serialize()?;
                self.unsaved_changes = false;
                Ok(n_total_annots)
            }
            None => Err(format!("Annotations not initialized")),
        }
    }

    pub fn maxo_n_terms(&self) -> usize {
        match &self.maxo {
            Some(maxo) => count_terms(maxo, "MAXO"),
            None => 0
        }
    }

    pub fn n_annotations(&self) -> usize {
        match &self.annotation_container {
            Some(container) => {
                container.annotation_count()
            },
            None => 0,
        }
    }

    pub fn n_annotated_hpo(&self) -> usize {
        match &self.annotation_container {
            Some(container) => {
                container.annotated_hpo_count()
            },
            None => 0,
        }
    }

    pub fn do_annotation_qc(&self) -> Vec<QcReportEntry> {
        let hpo = match &self.hpo {
            Some(hpo) => hpo,
            None => { return vec![QcReportEntry::error("Failed to cleanup", "HPO not initialized")]; },
        };

        let maxo = match &self.maxo {
            Some(maxo) => maxo,
            None => { return vec![QcReportEntry::error("Failed to cleanup", "MAxO not initialized")]; }
        };

        let container = match &self.annotation_container {
            Some(container) => container,
            None => { return vec![QcReportEntry::error("Failed to cleanup", "Annotations not initialized")]; }
        };
        let annot_qc = AnnotationQc::new(hpo.clone(), maxo.clone());

        annot_qc.do_qc(&container.get_sorted_annotations())
    }


    /// Read what the current ontology files say about their term ids
    fn term_indexes(&self) -> Result<(TermIndex, TermIndex), String> {
        let index = |path: Result<String, String>, prefix: &str| -> Result<TermIndex, String> {
            let path = path?;
            let json = std::fs::read_to_string(&path).map_err(|e| format!("Could not read {path}: {e}"))?;
            TermIndex::from_json(&json, prefix)
        };
        Ok((
            index(self.settings.get_hp_json_path().map(|p| p.to_string()).map_err(|e| e.to_string()), "HP:")?,
            index(self.settings.get_maxo_json_path().map(|p| p.to_string()).map_err(|e| e.to_string()), "MAXO:")?,
        ))
    }

    pub fn check_ontology_updates(&self) -> Result<UpdateReport, String> {
        let container = self.annotation_container.as_ref().ok_or("Load the annotations first")?;
        let (hpo, maxo) = self.term_indexes()?;
        Ok(ontology_update::report(&container.get_sorted_annotations(), &hpo, &maxo))
    }

    /// Change labels and replaced ids. Obsolete terms without a replacement are left alone.
    pub fn apply_ontology_updates(&mut self) -> Result<usize, String> {
        let (hpo, maxo) = self.term_indexes()?;
        let container = self.annotation_container.as_mut().ok_or("Load the annotations first")?;
        let mut n_changed = 0;
        let annotations = container.get_sorted_annotations().iter()
            .map(|old| {
                let new = ontology_update::updated(old, &hpo, &maxo);
                if new != *old {
                    n_changed += 1;
                }
                new
            })
            .collect();
        container.update_annotations(annotations);
        container.update_omitted(&hpo);
        if n_changed > 0 {
            self.unsaved_changes = true;
        }
        Ok(n_changed)
    }

    /// Delete every annotation that uses this term (for obsolete terms without a replacement)
    pub fn delete_annotations_of_term(&mut self, term_id: &str) -> Result<usize, String> {
        let container = self.annotation_container.as_mut().ok_or("Load the annotations first")?;
        let mut doomed = container.get_annots_for_hpo(term_id);
        doomed.extend(container.get_annots_for_maxo(term_id));
        let n_deleted = doomed.iter().filter(|a| container.remove_annotation(a)).count();
        if n_deleted > 0 {
            self.unsaved_changes = true;
        }
        Ok(n_deleted)
    }

    /// Add this term to the list of terms that we  cannot currently annotated
    /// because (for instance) we need to create a new MAxO term.
    pub fn set_not_annotated(&mut self, hpo_string: String) {
        let hpo_dto = match TermDto::from_string(hpo_string) {
            Ok(dto) => dto,
            Err(_) => return (),
        };
        if let Some(ref mut contain) =  self.annotation_container {
            contain.omit_term(hpo_dto);
            self.unsaved_changes = true;
        };
    }

}
