# The start script of each CKAN image sources this file, because it leaves a placeholder for the DataPusher's token.
ckan config-tool "$CKAN_INI" "ckan.datapusher.api_token=$(ckan --config "$CKAN_INI" user token add "$CKAN_SYSADMIN_NAME" datapusher | tail -n 1 | tr -d '\t')"
