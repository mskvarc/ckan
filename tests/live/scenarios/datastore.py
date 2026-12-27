"""DataStore tables, their records and their functions."""

FIELDS = [{"id": "station", "type": "text"}, {"id": "count", "type": "int4"}]
RECORDS = [{"station": "North", "count": 1}, {"station": "South", "count": 2}, {"station": "East", "count": 3}, {"station": "West", "count": 4}]
# How older releases answer what 2.12 added: they refuse some of it, and fail on some of it.
REFUSED = {"2.10": "Validation Error", "2.11": "Validation Error"}
FAILS_ON_2_11 = {"2.10": "Validation Error", "2.11": "Internal Server Error"}
FAILS = {"2.10": "Internal Server Error", "2.11": "Internal Server Error"}


def new_table(recorder, dataset, name, **changed):
    """Creates a table and returns its resource's id. It has four records, unless you give other fields and records."""
    table = {"resource": {"package_id": dataset, "name": name}, "fields": FIELDS, "records": RECORDS, "primary_key": ["station"], **changed}
    return recorder.must("datastore_create", table)["resource_id"]


def searches(recorder):
    table = recorder.resources["table"]
    recorder.record("datastore_search", {"resource_id": table})
    narrowed = {
        "resource_id": table,
        "filters": {"station": ["North", "South"]},
        "q": {"station": "nort:*"},
        "plain": False,
        "language": "english",
        "distinct": True,
        "limit": 2,
        "offset": 0,
        "fields": ["station", "count"],
        "sort": ['"station" asc', '"count" desc nulls last'],
        "include_total": False,
    }
    recorder.record("datastore_search", narrowed, case="narrowed")
    recorder.record("datastore_search", {"resource_id": table, "q": "north"}, case="ranked")
    recorder.record("datastore_search", {"resource_id": table, "full_text": "North"}, case="full-text")
    for records_format in ("lists", "csv", "tsv"):
        recorder.record("datastore_search", {"resource_id": table, "records_format": records_format}, case=records_format)
    recorder.record("datastore_search", {"resource_id": "seeded_readings", "limit": 0}, case="alias")
    recorder.record("datastore_search", {"resource_id": table, "limit": 2, "include_next_page": True}, case="next-page", error=REFUSED)
    recorder.record("datastore_search", {"resource_id": table, "filters": {"count": {"gte": 2, "lt": 4}}}, case="range", error=FAILS_ON_2_11)
    either = {"$or": [{"station": "North"}, {"count": {"gt": 3}}]}
    recorder.record("datastore_search", {"resource_id": table, "filters": either}, case="or", error=REFUSED)
    either = [{"station": "North"}, {"count": {"gt": 3}}]
    recorder.record("datastore_search", {"resource_id": table, "filters": either}, case="list-of-filters", error=FAILS_ON_2_11)
    recorder.record("datastore_search", {"resource_id": table, "no_such_argument": 1}, case="unknown-argument", error="Validation Error")
    recorder.record("datastore_search_sql", {"sql": f'SELECT station, count FROM "{table}" ORDER BY count LIMIT 2'})
    recorder.record("datastore_search_sql", {"sql": "SELECT 1; SELECT 2"}, case="two-statements", error="Validation Error")
    recorder.record("datastore_info", {"id": table})
    recorder.record("datastore_info", {"id": "seeded_readings"}, case="alias")
    # This is the argument's documented name, but 2.10 doesn't read it.
    recorder.record("datastore_info", {"resource_id": table}, case="resource-id", error={"2.10": "Validation Error"})
    # Releases before 2.12 ignore both arguments and return everything.
    recorder.record("datastore_info", {"id": table, "include_meta": False, "include_fields_schema": False}, case="fields-only")


def tables(recorder, dataset):
    draft = {
        "resource": {"package_id": dataset, "name": "created"},
        "aliases": [recorder.name("alias").replace("-", "_")],
        "fields": [{"id": "station", "type": "text", "info": {"label": "Station", "notes": "Its name"}}, {"id": "count", "type": "int4"}],
        "records": RECORDS,
        "primary_key": ["station"],
        "indexes": [["count"]],
        "calculate_record_count": True,
    }
    table = recorder.record("datastore_create", draft)["resource_id"]
    changed = {"resource_id": table, "fields": [*FIELDS, {"id": "added", "type": "bool"}], "force": True}
    recorder.record("datastore_create", changed, case="add-field")
    added = {"resource_id": table, "records": [{"station": "Centre", "count": 5}], "force": True, "include_records": True}
    recorder.record("datastore_create", added, case="include-records")
    fewer = {"resource_id": table, "fields": FIELDS, "delete_fields": True, "force": True}
    # 2.10 ignores the argument and keeps the field.
    recorder.record("datastore_create", fewer, case="delete-fields")
    recorder.record("datastore_search", {"resource_id": table, "limit": 0}, case="after-delete-fields")
    recorder.record("datastore_create", {"resource_id": table, "force": True, "no_such_argument": 1}, case="unknown-argument")

    written = [{"station": "North", "count": 10}, {"station": "Coast", "count": 6}]
    recorder.record("datastore_upsert", {"resource_id": table, "records": written, "method": "upsert", "calculate_record_count": True})
    echoed = {"resource_id": table, "records": written, "include_records": True}
    recorder.record("datastore_upsert", echoed, case="include-records")
    recorder.record("datastore_upsert", {"resource_id": table, "records": [], "no_such_argument": 1}, case="unknown-argument")
    # The answer repeats the argument, which shows that releases before 2.12 read "background" as false.
    counted = {"resource_id": table, "records": [], "calculate_record_count": "background"}
    recorder.record("datastore_upsert", counted, case="background-count")
    recorder.record("datastore_upsert", {"resource_id": table, "records": [{"station": "Dry", "count": 7}], "method": "insert", "dry_run": True}, case="dry-run")
    recorder.record("datastore_upsert", {"resource_id": table, "records": [{"station": "x", "count": "many"}]}, case="wrong-type", error="Validation Error")


def odd_names(recorder, dataset):
    """Field names that mean something to CKAN or to a client."""
    fields = [{"id": "$price", "type": "numeric"}, {"id": "total", "type": "int4"}, {"id": "records", "type": "text"}, {"id": "a,b", "type": "text"}]
    records = [{"$price": 1.5, "total": 7, "records": "x", "a,b": "first"}, {"$price": 2.5, "total": None, "records": "y", "a,b": "second"}]
    table = new_table(recorder, dataset, "odd-names", fields=fields, records=records, primary_key=["$price"])
    recorder.record("datastore_search", {"resource_id": table}, case="odd-names")
    ordered = {"resource_id": table, "fields": ["a,b", "$price"], "sort": ['"a,b" desc', '"$price" asc']}
    recorder.record("datastore_search", ordered, case="odd-names-in-order")
    # From 2.12 on, a name that starts with `$` is an operator in a filter, unless you put another one in front.
    recorder.record("datastore_search", {"resource_id": table, "filters": {"$price": 1.5}}, case="dollar", error={"2.12": "Validation Error"})
    recorder.record("datastore_search", {"resource_id": table, "filters": {"$$price": 1.5}}, case="doubled-dollar", error=REFUSED)
    # Before 2.12, CKAN uses the name `j` in its own query. From then on it uses `select_cols`.
    fields = [{"id": "j", "type": "int4"}, {"id": "select_cols", "type": "int4"}]
    table = new_table(recorder, dataset, "clashing-names", fields=fields, records=[{"j": 1, "select_cols": 2}], primary_key=["j"])
    recorder.record("datastore_search", {"resource_id": table}, case="clashing-names")
    recorder.record("datastore_search", {"resource_id": table, "records_format": "lists"}, case="clashing-names-as-lists")


def faults(recorder, dataset):
    """What a call does on top of what it was asked to do."""
    # The first search makes 2.12 remember the number of records, and `true` doesn't change that afterwards.
    table = new_table(recorder, dataset, "counted")
    recorder.must("datastore_search", {"resource_id": table, "limit": 0})
    recorder.must("datastore_upsert", {"resource_id": table, "records": [{"station": "Coast"}], "calculate_record_count": True})
    recorder.record("datastore_search", {"resource_id": table, "limit": 0}, case="after-count-now")
    # Older releases first take the records of the page, and then leave out the ones that are equal.
    twice = [{"station": "a", "count": 1}, {"station": "a", "count": 2}, {"station": "b", "count": 3}]
    table = new_table(recorder, dataset, "repeated", records=twice, primary_key=["count"])
    distinct = {"resource_id": table, "distinct": True, "fields": ["station"], "sort": ['"station" asc'], "limit": 2}
    recorder.record("datastore_search", distinct, case="distinct")

    # 2.12 writes the record, but can't write the answer.
    table = new_table(recorder, dataset, "timed", fields=[{"id": "station", "type": "text"}, {"id": "opens", "type": "time"}], records=[])
    timed = {"resource_id": table, "records": [{"station": "North", "opens": "08:30"}], "include_records": True}
    recorder.record("datastore_upsert", timed, case="include-records-with-a-time", error={"2.12": "not CKAN"})
    recorder.record("datastore_search", {"resource_id": table}, case="after-include-records-with-a-time")
    table = new_table(recorder, dataset, "described", fields=[{"id": "station", "type": "text"}, {"id": "details", "type": "json"}], records=[])
    described = {"resource_id": table, "records": [{"station": "North", "details": {"ok": True}}], "include_records": True}
    recorder.record("datastore_upsert", described, case="include-records-with-json")


def deletions(recorder, dataset):
    table = new_table(recorder, dataset, "emptied")
    recorder.record("datastore_records_delete", {"resource_id": table, "filters": {"station": "North"}, "calculate_record_count": True})
    asked = {"resource_id": table, "filters": {"station": "South"}, "include_deleted_records": True}
    if recorder.has("datastore_records_delete"):
        recorder.record("datastore_records_delete", asked, case="include-deleted-records")
        recorder.record("datastore_records_delete", {"resource_id": table, "filters": {"station": "x"}, "no_such_argument": 1}, case="unknown-argument")
        ranged = {"resource_id": table, "filters": {"count": {"gt": 3}}}
        recorder.record("datastore_records_delete", ranged, case="range", error=FAILS)
        recorder.record("datastore_search", {"resource_id": table}, case="after-range-delete")

        recorder.record("datastore_records_delete", {"resource_id": table, "filters": {}}, case="every-record")

    # Every record matches an empty filter. After this, 2.10 takes the resource for one without a table.
    table = new_table(recorder, dataset, "cleared")
    recorder.record("datastore_delete", {"resource_id": table, "filters": {"_id": None}}, case="no-record")
    no_value = {"2.10": "Internal Server Error", "2.11": "Validation Error"}
    recorder.record("datastore_delete", {"resource_id": table, "filters": {"station": []}}, case="no-value", error=no_value)
    recorder.record("datastore_search", {"resource_id": table}, case="after-delete-of-no-record")
    recorder.record("datastore_delete", {"resource_id": table, "filters": {}}, case="empty-filter")
    recorder.record("datastore_search", {"resource_id": table}, case="after-empty-filter")
    recorder.record("resource_show", {"id": table}, case="after-empty-filter")

    table = new_table(recorder, dataset, "dropped")
    recorder.record("datastore_delete", {"resource_id": table, "filters": {"station": "North"}}, case="filters")
    asked = {"resource_id": table, "filters": {"station": "South"}, "include_deleted_records": True}
    recorder.record("datastore_delete", asked, case="include-deleted-records", error=REFUSED)
    recorder.record("datastore_delete", {"resource_id": table, "filters": {"count": {"gt": 3}}}, case="range", error=FAILS)
    recorder.record("datastore_delete", {"resource_id": table, "filters": [{"station": "East"}]}, case="list-of-filters", error="Validation Error")
    recorder.record("datastore_delete", {"resource_id": table, "filters": {}, "no_such_argument": 1}, case="unknown-argument", error="Validation Error")
    recorder.record("datastore_delete", {"resource_id": table})


def functions(recorder, dataset):
    name = recorder.name("trigger").replace("-", "_")
    body = "BEGIN NEW.count := NEW.count + 1; RETURN NEW; END;"
    recorder.record("datastore_function_create", {"name": name, "rettype": "trigger", "definition": body, "or_replace": True})
    triggered = {"resource": {"package_id": dataset, "name": "triggered"}, "fields": FIELDS, "records": RECORDS, "triggers": [{"function": name}]}
    table = recorder.record("datastore_create", triggered, case="triggers")["resource_id"]
    recorder.record("datastore_run_triggers", {"resource_id": table})
    # 2.12 counts the rows but never commits the update. The table stays locked, so nothing here may write to it again.
    recorder.record("datastore_search", {"resource_id": table}, case="after-run-triggers")
    # `argmode` is new in 2.12. You can tell what an older site makes of it from the arguments of the function it
    # creates.
    arguments = [{"argname": "given", "argtype": "int4"}, {"argname": "doubled", "argtype": "int4", "argmode": "out"}]
    typed = {"name": recorder.name("function").replace("-", "_"), "arguments": arguments, "rettype": "int4", "definition": "BEGIN doubled := given * 2; END;"}
    recorder.record("datastore_function_create", typed, case="argmode")
    recorder.record("datastore_function_delete", {"name": typed["name"], "if_exists": True})


def run(recorder):
    dataset = recorder.must("package_create", {"name": recorder.name("tables"), "owner_org": "seeded-organization"})["id"]
    searches(recorder)
    tables(recorder, dataset)
    odd_names(recorder, dataset)
    faults(recorder, dataset)
    deletions(recorder, dataset)
    functions(recorder, dataset)
