//! The operations of the bundled plugins, to compare with the action lists.

use crate::{
    coverage::Operation,
    operations::{typed, without_options},
};
use ckan::{
    http::operation::{
        ActivityCreate,
        ActivityDataShow,
        ActivityDelete,
        ActivityDeleteAll,
        ActivityDeleteAllButLatest,
        ActivityDeleteBetween,
        ActivityDeleteCounts,
        ActivityDeleteOlderThan,
        ActivityDiff,
        ActivityShow,
        DashboardActivityList,
        DashboardMarkActivitiesOld,
        DashboardNewActivitiesCount,
        DatapusherStatus,
        DatapusherSubmit,
        DatastoreCreate,
        DatastoreCreateWithResource,
        DatastoreDelete,
        DatastoreDropTable,
        DatastoreFunctionCreate,
        DatastoreFunctionDelete,
        DatastoreInfo,
        DatastoreRecordsDelete,
        DatastoreRecordsDeleteAll,
        DatastoreRunTriggers,
        DatastoreSearch,
        DatastoreSearchCsv,
        DatastoreSearchLists,
        DatastoreSearchSql,
        DatastoreSearchTsv,
        DatastoreUpsert,
        GroupActivityList,
        OrganizationActivityList,
        PackageActivityList,
        RecentlyChangedPackagesActivityList,
        SendEmailNotifications,
        UserActivityList,
    },
    model::{ActivityObjectType, ArgumentMode, DiffType, FieldType, FunctionArgument, OtherFields, Record, RecordCount, TableResourceDraft, UpsertMethod},
    query::{filter::field, sort::Order},
};
use jiff::civil::{DateTime, date};
use std::num::NonZeroU32;

/// The operations of the `datastore`, `datapusher` and `activity` plugins.
pub(crate) fn plugins() -> Vec<Operation> {
    [
        searches(),
        tables(),
        deletions(),
        functions(),
        datapusher(),
        activity_lists(),
        single_activities(),
        activity_deletions(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Some time.
fn noon() -> DateTime {
    date(2025, 1, 1).at(12, 0, 0, 0)
}

fn searches() -> Vec<Operation> {
    /// A `datastore_search` operation, once alone and once with every argument it has. `full_text` is one that not
    /// every format can take together with the others.
    macro_rules! search {
        ($operation:ident $(, $full_text:ident)?) => {
            typed(
                &$operation::builder("a").build(),
                &$operation::builder("a")
                    .filters(field("b").is("c"))
                    .q("d")
                    $(.$full_text("e"))?
                    .with_operators()
                    .language("english")
                    .distinct()
                    .fields(["b"])
                    .sort([Order::ascending("b")])
                    .limit(1)
                    .offset(1)
                    .without_total()
                    .include_next_page()
                    .build(),
            )
        };
    }
    vec![
        search!(DatastoreSearch, full_text),
        search!(DatastoreSearchLists),
        without_options(&DatastoreSearchCsv::builder("a").full_text("b").build()),
        without_options(&DatastoreSearchTsv::builder("a").full_text("b").build()),
        search!(DatastoreSearchCsv),
        search!(DatastoreSearchTsv),
        without_options(&DatastoreSearchSql::builder("SELECT 1").build()),
        typed(
            &DatastoreInfo::builder("a").build(),
            &DatastoreInfo::builder("a").without_meta().without_fields_schema().build(),
        ),
    ]
}

fn tables() -> Vec<Operation> {
    let resource = TableResourceDraft::builder("a").build();
    let record = || Record::default().with("b", 1);
    let create = DatastoreCreate::builder("a")
        .fields([("b", FieldType::Integer)])
        .delete_fields()
        .records([record()])
        .include_records()
        .aliases(["c"])
        .primary_key(["b"])
        .indexes(["b"])
        .triggers(["d"])
        .calculate_record_count(RecordCount::Now)
        .force();
    let create_with_resource = DatastoreCreateWithResource::builder(&resource)
        .fields([("b", FieldType::Integer)])
        .records([record()])
        .include_records()
        .aliases(["c"])
        .primary_key(["b"])
        .indexes(["b"])
        .triggers(["d"])
        .calculate_record_count(RecordCount::Now);
    let upsert = DatastoreUpsert::builder("a", [record()])
        .method(UpsertMethod::Insert)
        .include_records()
        .calculate_record_count(RecordCount::Now)
        .dry_run()
        .force();
    vec![
        typed(&DatastoreCreate::builder("a").build(), &create.build()),
        typed(&DatastoreCreateWithResource::builder(&resource).build(), &create_with_resource.build()),
        typed(&DatastoreUpsert::builder("a", [record()]).build(), &upsert.build()),
    ]
}

fn deletions() -> Vec<Operation> {
    /// An operation that deletes some records, once alone and once with every argument it has.
    macro_rules! deletion {
        ($operation:ident) => {
            typed(
                &$operation::builder("a", field("b").is(1)).build(),
                &$operation::builder("a", field("b").is(1))
                    .include_deleted_records()
                    .calculate_record_count(RecordCount::Now)
                    .force()
                    .build(),
            )
        };
    }
    let delete_all = DatastoreRecordsDeleteAll::builder("a").calculate_record_count(RecordCount::Now).force();
    vec![
        deletion!(DatastoreDelete),
        deletion!(DatastoreRecordsDelete),
        typed(&DatastoreDropTable::builder("a").build(), &DatastoreDropTable::builder("a").force().build()),
        typed(&DatastoreRecordsDeleteAll::builder("a").build(), &delete_all.build()),
    ]
}

fn functions() -> Vec<Operation> {
    let create = DatastoreFunctionCreate::builder("a", "BEGIN END;")
        .arguments([FunctionArgument::new("b", "int4").with_mode(ArgumentMode::Out)])
        .rettype("int4")
        .or_replace();
    vec![
        typed(&DatastoreFunctionCreate::builder("a", "BEGIN END;").build(), &create.build()),
        typed(
            &DatastoreFunctionDelete::builder("a").build(),
            &DatastoreFunctionDelete::builder("a").if_exists().build(),
        ),
        without_options(&DatastoreRunTriggers::builder("a").build()),
    ]
}

fn datapusher() -> Vec<Operation> {
    vec![
        typed(
            &DatapusherSubmit::builder("a").build(),
            &DatapusherSubmit::builder("a").set_url_type().ignore_hash().build(),
        ),
        without_options(&DatapusherStatus::builder("a").build()),
    ]
}

fn activity_lists() -> Vec<Operation> {
    /// A list, once alone and once with every argument it has: the ones every list has, and the ones that are named.
    macro_rules! list {
        ($operation:ident($($record:literal)?) $(.$setter:ident($($value:expr)?))*) => {
            typed(
                &$operation::builder($($record)?).build(),
                &$operation::builder($($record)?)
                    $(.$setter($($value)?))*
                    .limit(1)
                    .offset(1)
                    .build(),
            )
        };
    }
    vec![
        list!(
            PackageActivityList("a")
                .activity_types(["changed package"])
                .exclude_activity_types(["new package"])
                .include_hidden_activity()
                .before(noon())
                .after(noon())
        ),
        list!(
            GroupActivityList("a")
                .activity_types(["changed group"])
                .include_hidden_activity()
                .before(noon())
                .after(noon())
        ),
        list!(
            OrganizationActivityList("a")
                .activity_types(["changed organization"])
                .include_hidden_activity()
                .before(noon())
                .after(noon())
        ),
        list!(UserActivityList("a").before(noon()).after(noon())),
        list!(RecentlyChangedPackagesActivityList()),
        list!(DashboardActivityList().before(noon()).after(noon())),
        list!(DashboardNewActivitiesCount().before(noon()).after(noon())),
    ]
}

fn single_activities() -> Vec<Operation> {
    let create = || ActivityCreate::builder().user_id("a").object_id("b").activity_type("changed package");
    let whole = create().data(OtherFields::default().with("c", 1)).permission_labels(["public"]);
    let show = ActivityDataShow::builder("a").object_type(ActivityObjectType::Dataset);
    let diff = || ActivityDiff::builder("a", ActivityObjectType::Dataset);
    vec![
        without_options(&ActivityShow::builder("a").build()),
        typed(&ActivityDataShow::builder("a").build(), &show.build()),
        typed(&diff().build(), &diff().diff_type(DiffType::Html).build()),
        typed(&create().build(), &whole.build()),
        without_options(&DashboardMarkActivitiesOld::builder().build()),
        without_options(&SendEmailNotifications::builder().build()),
    ]
}

fn activity_deletions() -> Vec<Operation> {
    let between = || ActivityDeleteBetween::builder(noon(), noon());
    let older_than = || ActivityDeleteOlderThan::builder(NonZeroU32::MIN);
    vec![
        without_options(&ActivityDelete::builder("a").build()),
        typed(&between().build(), &between().batch_size(1).build()),
        typed(&older_than().build(), &older_than().batch_size(1).build()),
        without_options(&ActivityDeleteAllButLatest::builder(NonZeroU32::MIN).build()),
        typed(&ActivityDeleteAll::builder().build(), &ActivityDeleteAll::builder().batch_size(1).build()),
        without_options(&ActivityDeleteCounts::builder().build()),
    ]
}
