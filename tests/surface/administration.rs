//! The operations on tags, vocabularies, translations, files, jobs, task statuses and the site itself, to compare with
//! the action lists.

use crate::{
    coverage::Operation,
    operations::{typed, without_options},
};
use ckan::{
    http::{
        Upload,
        operation::{
            ConfigOptionList,
            ConfigOptionShow,
            ConfigOptionUpdate,
            FileCreate,
            FileDelete,
            FileOwnerScan,
            FileOwnerScanSelf,
            FileOwnershipTransfer,
            FilePin,
            FileRegister,
            FileRename,
            FileShow,
            FileUnpin,
            HelpShow,
            JobCancel,
            JobClear,
            JobClearAll,
            JobList,
            JobListIds,
            JobShow,
            LicenseList,
            StatusShow,
            TagAutocomplete,
            TagCreate,
            TagDelete,
            TagList,
            TagListAllFields,
            TagSearch,
            TagShow,
            TaskStatusDelete,
            TaskStatusShow,
            TaskStatusShowOfEntity,
            TaskStatusUpdate,
            TaskStatusUpdateMany,
            TermTranslationShow,
            TermTranslationShowAll,
            TermTranslationUpdate,
            TermTranslationUpdateMany,
            VocabularyCreate,
            VocabularyDelete,
            VocabularyList,
            VocabularyShow,
            VocabularyUpdate,
        },
    },
    model::{FileField, FileOrder, FileOwner, TaskStatusDraft, TermTranslationDraft},
};
use jiff::civil::date;

/// The operations on things a sysadmin looks after.
pub(crate) fn administration() -> Vec<Operation> {
    [tags(), vocabularies(), translations(), files(), owned_files(), jobs(), task_statuses(), site()]
        .into_iter()
        .flatten()
        .collect()
}

fn tags() -> Vec<Operation> {
    let search = TagSearch::builder(["a"]).vocabulary_id("b").limit(1).offset(1);
    let autocomplete = TagAutocomplete::builder("a").vocabulary_id("b").limit(1).offset(1);
    let show = TagShow::builder("a").vocabulary_id("b").include_datasets();
    vec![
        typed(&TagList::builder().build(), &TagList::builder().query("a").vocabulary_id("b").build()),
        typed(
            &TagListAllFields::builder().build(),
            &TagListAllFields::builder().query("a").vocabulary_id("b").build(),
        ),
        typed(&TagSearch::builder(["a"]).build(), &search.build()),
        typed(&TagAutocomplete::builder("a").build(), &autocomplete.build()),
        typed(&TagShow::builder("a").build(), &show.build()),
        without_options(&TagCreate::builder("ab", "c").build()),
        typed(&TagDelete::builder("a").build(), &TagDelete::builder("a").vocabulary_id("b").build()),
    ]
}

fn vocabularies() -> Vec<Operation> {
    vec![
        without_options(&VocabularyList::builder().build()),
        without_options(&VocabularyShow::builder("a").build()),
        typed(&VocabularyCreate::builder("ab").build(), &VocabularyCreate::builder("ab").tags(["cd"]).build()),
        typed(
            &VocabularyUpdate::builder("a").build(),
            &VocabularyUpdate::builder("a").name("ab").tags(["cd"]).build(),
        ),
        without_options(&VocabularyDelete::builder("a").build()),
    ]
}

fn translations() -> Vec<Operation> {
    let draft = || TermTranslationDraft::builder().term("a").lang_code("de").term_translation("b").build();
    vec![
        typed(
            &TermTranslationShow::builder(["a"]).build(),
            &TermTranslationShow::builder(["a"]).lang_codes(["de"]).build(),
        ),
        typed(
            &TermTranslationShowAll::builder().build(),
            &TermTranslationShowAll::builder().lang_codes(["de"]).build(),
        ),
        without_options(&TermTranslationUpdate::builder(&draft()).build()),
        without_options(&TermTranslationUpdateMany::builder([draft()]).build()),
    ]
}

fn files() -> Vec<Operation> {
    let create = || FileCreate::builder().upload(Upload::new("a.txt", "b"));
    vec![
        typed(&create().build(), &create().name("a.txt").storage("default").build()),
        typed(&FileRegister::builder("a").build(), &FileRegister::builder("a").storage("default").build()),
        without_options(&FileShow::builder("a").build()),
        without_options(&FileRename::builder("a", "b").build()),
        without_options(&FilePin::builder("a").build()),
        without_options(&FileUnpin::builder("a").build()),
        without_options(&FileDelete::builder("a").build()),
    ]
}

fn owned_files() -> Vec<Operation> {
    let sort = || [FileOrder::ascending(FileField::Name)];
    let owner = || FileOwner::dataset("b");
    let transfer = || FileOwnershipTransfer::builder("a", owner());
    let scan = FileOwnerScan::builder(owner()).start(1).rows(1).sort(sort());
    let scan_self = FileOwnerScanSelf::builder().start(1).rows(1).sort(sort());
    vec![
        typed(&transfer().build(), &transfer().force().pin().build()),
        typed(&FileOwnerScan::builder(owner()).build(), &scan.build()),
        typed(&FileOwnerScanSelf::builder().build(), &scan_self.build()),
    ]
}

fn jobs() -> Vec<Operation> {
    let ids = JobListIds::builder().queues(["a"]).limit(1);
    let ids = typed(&JobListIds::builder().build(), &ids.build());
    vec![
        typed(&JobList::builder().build(), &JobList::builder().queues(["a"]).limit(1).build()),
        Operation { since: Some("2.12"), ..ids },
        without_options(&JobShow::builder("a").build()),
        without_options(&JobCancel::builder("a").build()),
        without_options(&JobClear::builder("a").build()),
        without_options(&JobClearAll::builder().build()),
    ]
}

fn task_statuses() -> Vec<Operation> {
    let draft = || {
        TaskStatusDraft::builder()
            .entity_id("a")
            .entity_type("resource")
            .task_type("b")
            .key("c")
            .value("d")
    };
    let whole = draft().id("e").state("complete").error("f").last_updated(date(2025, 1, 1).at(12, 0, 0, 0));
    vec![
        without_options(&TaskStatusShow::builder("a").build()),
        without_options(&TaskStatusShowOfEntity::builder("a").task_type("b").key("c").build()),
        typed(
            &TaskStatusUpdate::builder(&draft().build()).build(),
            &TaskStatusUpdate::builder(&whole.build()).build(),
        ),
        without_options(&TaskStatusUpdateMany::builder([draft().build()]).build()),
        without_options(&TaskStatusDelete::builder("a").build()),
    ]
}

fn site() -> Vec<Operation> {
    let options = [
        "ckan.homepage_style",
        "ckan.site_about",
        "ckan.site_custom_css",
        "ckan.site_description",
        "ckan.site_intro_text",
        "ckan.site_logo",
        "ckan.site_title",
        "ckan.site_url",
        "ckan.theme",
    ];
    let update = ConfigOptionUpdate::builder()
        .options(options.map(|option| (option, "a")))
        .logo_upload(Upload::new("a.png", "b"));
    vec![
        without_options(&StatusShow::builder().build()),
        without_options(&HelpShow::builder("a").build()),
        without_options(&LicenseList::builder().build()),
        without_options(&ConfigOptionList::builder().build()),
        without_options(&ConfigOptionShow::builder("a").build()),
        typed(&ConfigOptionUpdate::builder().build(), &update.build()),
    ]
}
