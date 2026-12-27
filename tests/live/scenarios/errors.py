"""One answer for every kind of error we can get a site to give."""

ACTION = "/api/3/action/package_show"


def kinds(recorder):
    recorder.record("package_show", {}, case="missing-value", error="Validation Error")
    nested = {"name": "Not A Name", "owner_org": "no-such-organization", "resources": [{"url": "https://example.org/a"}, {"url": "", "size": "large"}]}
    recorder.record("package_create", nested, case="invalid", error="Validation Error")
    recorder.record("package_show", {"id": "no-such-dataset"}, case="not-found", error="Not Found Error")
    recorder.record("package_show", {"id": "seeded-private-dataset"}, case="not-authorized", user=None, error="Authorization Error")
    recorder.record("package_create", {"name": recorder.name("malformed"), "tags": "not a list"}, case="integrity", error="Integrity Error")
    recorder.record("package_search", {"sort": "name sideways"}, case="search-query", error="Search Query Error")
    recorder.record("package_search", {"q": "{!no_such_parser}x"}, case="search", error="Search Error")
    recorder.record("help_show", {"name": "no_such_action"}, case="not-found", error="Not Found Error")
    recorder.record("no_such_action", error="bare string")
    recorder.record("package_list", {"no_such_argument": 1}, case="unknown-argument")


def malformed(recorder):
    recorder.record_raw("bad-json", ACTION, b'{"id": ', kind="bare string")
    recorder.record_raw("array", ACTION, b"[]", kind="bare string")
    recorder.record_raw("html-page", "/no-such-page", b"{}", kind="not CKAN")
    recorder.record_raw("empty-body", "/api/3/action/status_show", b"")


def search_server_down(recorder):
    recorder.site.stop_search()
    try:
        recorder.record("package_search", {"q": "seeded"}, case="search-connection", error="Search Connection Error")
        lost = {"name": recorder.name("not-indexed"), "owner_org": "seeded-organization"}
        recorder.record("package_create", lost, case="search-index", error="Search Index Error")
    finally:
        recorder.site.start_search()


def run(recorder):
    kinds(recorder)
    malformed(recorder)
    search_server_down(recorder)
