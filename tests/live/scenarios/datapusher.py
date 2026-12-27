"""The jobs of the DataPusher."""

import time

from sites import Upload


def run(recorder):
    dataset = recorder.must("package_create", {"name": recorder.name("pushed"), "owner_org": "seeded-organization"})["id"]
    form = {"package_id": dataset, "name": "pushed", "upload": Upload("pushed.csv", b"station,reading\nNorth,1.5\n", "text/csv")}
    resource = recorder.must("resource_create", form=form)["id"]
    recorder.record("datapusher_status", {"resource_id": resource}, case="never-submitted", error="Not Found Error")
    recorder.record("datapusher_submit", {"resource_id": resource, "ignore_hash": True})
    wait_until_done(recorder, resource)
    recorder.record("datapusher_status", {"resource_id": resource})
    recorder.record("datapusher_submit", {"resource_id": "no-such-resource"}, case="unknown-resource")


def wait_until_done(recorder, resource):
    for _ in range(120):
        if recorder.must("datapusher_status", {"resource_id": resource})["status"] == "complete":
            return
        time.sleep(0.5)
    recorder.problems.append(f"{recorder.release}: the DataPusher did not finish its job")
