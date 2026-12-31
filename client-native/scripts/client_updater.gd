extends Node
class_name ClientUpdater

## Server-First -> GitHub-Fallback online client auto-update checker and SHA-256 verified
## downloader for Civilization No. 192 (civ-192).
##
## Tier 1 (Server-First): Remember the last connected game server in `user://client_prefs.cfg`
##   and query `<origin>/api/version`. When the server hosts local packages under `/updates/`
##   (`local_updates_hosted == true` or a relative `/updates/...` `release_manifest_url`),
##   resolve manifest and asset URLs against the game server's HTTP/HTTPS origin so players
##   download directly from the game server without relying on GitHub reachability.
## Tier 2 (GitHub-Fallback): If the player has never connected to a server yet, the server
##   is unreachable, or the server does not host `/updates/` (404 / error / disabled),
##   automatically fall back to the GitHub Releases zero-rate-limit CDN `release-manifest.json`,
##   with graceful fallback to the GitHub REST API `/releases/latest` endpoint on HTTP 404.

signal update_check_completed(result: Dictionary)
signal update_available(latest_version: String, mandatory_protocol_upgrade: bool, download_url: String, expected_sha256: String, release_notes: String)
signal update_download_progress(bytes_downloaded: int, total_bytes: int)
signal update_verified_ready(local_archive_path: String, sha256_hex: String)
signal update_failed(reason: String)

const CURRENT_CLIENT_VERSION: String = "0.2.0"
const CURRENT_PROTOCOL_VERSION: int = 1
const DEFAULT_GITHUB_MANIFEST_URL: String = "https://github.com/Minorli/civ-192/releases/latest/download/release-manifest.json"
const DEFAULT_GITHUB_API_LATEST_URL: String = "https://api.github.com/repos/Minorli/civ-192/releases/latest"

const CLIENT_PREFS_PATH: String = "user://client_prefs.cfg"
const PREFS_SECTION_NETWORK: String = "network"
const PREFS_KEY_LAST_SERVER_URL: String = "last_connected_server_url"

const UPDATE_DIR_PATH: String = "user://updates"
const HASH_CHUNK_BYTES: int = 65536

enum CheckStage {
	IDLE,
	SERVER_BEACON,
	SERVER_MANIFEST,
	RELEASE_MANIFEST,
	GITHUB_API_FALLBACK,
}

@export var mirror_prefix: String = ""
@export var server_beacon_timeout_sec: float = 6.0
@export var manifest_timeout_sec: float = 12.0
@export var download_timeout_sec: float = 300.0
@export var auto_check_on_ready: bool = false
@export var auto_check_server_url: String = ""

var _beacon_request: HTTPRequest = null
var _manifest_request: HTTPRequest = null
var _download_request: HTTPRequest = null

var _check_stage: CheckStage = CheckStage.IDLE
var _active_mirror_prefix: String = ""
var _server_origin: String = ""
var _server_manifest_url: String = ""
var _active_manifest_url: String = DEFAULT_GITHUB_MANIFEST_URL
var _manifest_url: String = DEFAULT_GITHUB_MANIFEST_URL
var _beacon_data: Dictionary = {}

var _is_downloading: bool = false
var _download_target_user_path: String = ""
var _download_target_abs_path: String = ""
var _download_expected_sha256: String = ""
var _last_bytes_downloaded: int = -1


func _ready() -> void:
	_ensure_http_nodes()
	if auto_check_on_ready:
		check_for_updates(auto_check_server_url)


func _ensure_http_nodes() -> void:
	if _beacon_request == null:
		_beacon_request = HTTPRequest.new()
		_beacon_request.name = "VersionBeaconRequest"
		_beacon_request.use_threads = true
		add_child(_beacon_request)
		_beacon_request.request_completed.connect(_on_beacon_request_completed)

	if _manifest_request == null:
		_manifest_request = HTTPRequest.new()
		_manifest_request.name = "ReleaseManifestRequest"
		_manifest_request.use_threads = true
		add_child(_manifest_request)
		_manifest_request.request_completed.connect(_on_manifest_request_completed)

	if _download_request == null:
		_download_request = HTTPRequest.new()
		_download_request.name = "UpdateDownloadRequest"
		_download_request.use_threads = true
		add_child(_download_request)
		_download_request.request_completed.connect(_on_download_request_completed)


func _process(_delta: float) -> void:
	if not _is_downloading or _download_request == null:
		return
	var downloaded: int = _download_request.get_downloaded_bytes()
	if downloaded != _last_bytes_downloaded:
		_last_bytes_downloaded = downloaded
		var total: int = _download_request.get_body_size()
		update_download_progress.emit(downloaded, total)


## Persists the last connected game server URL to `user://client_prefs.cfg`.
static func remember_server_url(url: String) -> Error:
	var clean_url := url.strip_edges()
	if derive_server_origin(clean_url).is_empty():
		return ERR_INVALID_PARAMETER
	var cfg := ConfigFile.new()
	var load_err := cfg.load(CLIENT_PREFS_PATH)
	if load_err != OK and load_err != ERR_FILE_NOT_FOUND:
		push_warning("ClientUpdater: failed to read %s (%d), recreating prefs file" % [CLIENT_PREFS_PATH, load_err])
	cfg.set_value(PREFS_SECTION_NETWORK, PREFS_KEY_LAST_SERVER_URL, clean_url)
	return cfg.save(CLIENT_PREFS_PATH)


## Loads the previously persisted game server URL from `user://client_prefs.cfg`, if any.
static func load_last_server_url() -> String:
	var cfg := ConfigFile.new()
	if cfg.load(CLIENT_PREFS_PATH) != OK:
		return ""
	return str(cfg.get_value(PREFS_SECTION_NETWORK, PREFS_KEY_LAST_SERVER_URL, "")).strip_edges()


## Starts the Server-First -> GitHub-Fallback update check.
## If `server_ws_or_http_url` is empty, automatically loads `last_connected_server_url`
## from `user://client_prefs.cfg`. When present, Step 1 queries `<origin>/api/version`;
## if the server hosts `/updates/`, Step 2 fetches its local `release-manifest.json`
## directly before falling back to GitHub Releases CDN (and REST API on HTTP 404).
func check_for_updates(server_ws_or_http_url: String = "") -> void:
	_ensure_http_nodes()
	if _check_stage != CheckStage.IDLE:
		_beacon_request.cancel_request()
		_manifest_request.cancel_request()
		_check_stage = CheckStage.IDLE

	var explicit_url := server_ws_or_http_url.strip_edges()
	var effective_server_url := explicit_url
	var used_saved_server_url := false
	if effective_server_url.is_empty():
		effective_server_url = load_last_server_url()
		used_saved_server_url = not effective_server_url.is_empty()

	_server_origin = derive_server_origin(effective_server_url)
	_server_manifest_url = ""
	_active_mirror_prefix = mirror_prefix.strip_edges()
	_manifest_url = DEFAULT_GITHUB_MANIFEST_URL
	_active_manifest_url = DEFAULT_GITHUB_MANIFEST_URL

	_beacon_data = {
		"beacon_queried": false,
		"beacon_ok": false,
		"beacon_error": "",
		"effective_server_url": effective_server_url,
		"server_origin": _server_origin,
		"used_saved_server_url": used_saved_server_url,
		"local_updates_hosted": false,
		"server_manifest_url": "",
		"server_manifest_error": "",
		"server_protocol_version": CURRENT_PROTOCOL_VERSION,
		"min_compatible_client_version": "",
		"server_latest_client_version": "",
		"release_manifest_url": "",
		"download_mirror_prefix": "",
	}

	var beacon_url := derive_version_beacon_url(effective_server_url)
	if not beacon_url.is_empty():
		_beacon_data["beacon_queried"] = true
		_check_stage = CheckStage.SERVER_BEACON
		_beacon_request.timeout = server_beacon_timeout_sec
		var headers := PackedStringArray([
			"Accept: application/json",
			"User-Agent: civ192-client/%s" % CURRENT_CLIENT_VERSION,
		])
		var err := _beacon_request.request(beacon_url, headers)
		if err != OK:
			_beacon_data["beacon_error"] = "failed to initiate beacon request (%d)" % err
			_start_manifest_check()
		return

	_start_manifest_check()


func _on_beacon_request_completed(
	result: int,
	response_code: int,
	_headers: PackedStringArray,
	body: PackedByteArray
) -> void:
	if _check_stage != CheckStage.SERVER_BEACON:
		return

	if result == HTTPRequest.RESULT_SUCCESS and response_code == 200:
		var parsed: Variant = JSON.parse_string(body.get_string_from_utf8())
		if parsed is Dictionary:
			var d := parsed as Dictionary
			_beacon_data["beacon_ok"] = true
			if d.has("protocol_version"):
				_beacon_data["server_protocol_version"] = int(d["protocol_version"])
			if d.has("min_compatible_client_version"):
				_beacon_data["min_compatible_client_version"] = str(d["min_compatible_client_version"]).strip_edges()
			if d.has("latest_client_version"):
				_beacon_data["server_latest_client_version"] = str(d["latest_client_version"]).strip_edges()
			elif d.has("latest_known_client_version"):
				_beacon_data["server_latest_client_version"] = str(d["latest_known_client_version"]).strip_edges()
			elif d.has("client_version"):
				_beacon_data["server_latest_client_version"] = str(d["client_version"]).strip_edges()
			if d.has("download_mirror_prefix"):
				var srv_mirror := str(d["download_mirror_prefix"]).strip_edges()
				if not srv_mirror.is_empty():
					_beacon_data["download_mirror_prefix"] = srv_mirror
					_active_mirror_prefix = srv_mirror

			var has_local_flag := d.has("local_updates_hosted")
			var local_hosted := bool(d.get("local_updates_hosted", false))
			var custom_manifest := str(d.get("release_manifest_url", "")).strip_edges()
			var resolved_manifest := ""
			if not custom_manifest.is_empty():
				resolved_manifest = resolve_relative_url(_server_origin, custom_manifest)
				_beacon_data["release_manifest_url"] = resolved_manifest

			var points_to_server := false
			if not resolved_manifest.is_empty() and not _server_origin.is_empty():
				points_to_server = custom_manifest.begins_with("/") or derive_server_origin(resolved_manifest) == _server_origin

			if has_local_flag:
				_beacon_data["local_updates_hosted"] = local_hosted
				if local_hosted:
					_server_manifest_url = resolved_manifest if points_to_server else (_server_origin + "/updates/release-manifest.json")
				elif not resolved_manifest.is_empty() and not points_to_server:
					_manifest_url = resolved_manifest
			elif points_to_server:
				_beacon_data["local_updates_hosted"] = true
				_server_manifest_url = resolved_manifest
			elif not resolved_manifest.is_empty():
				_manifest_url = resolved_manifest
		else:
			_beacon_data["beacon_error"] = "invalid JSON payload from /api/version"
	else:
		_beacon_data["beacon_error"] = "beacon HTTP error (result=%d, status=%d)" % [result, response_code]

	if not _server_manifest_url.is_empty():
		_start_server_manifest_check()
		return

	_start_manifest_check()


func _start_server_manifest_check() -> void:
	_check_stage = CheckStage.SERVER_MANIFEST
	_active_manifest_url = _server_manifest_url
	_beacon_data["server_manifest_url"] = _server_manifest_url
	_manifest_request.timeout = manifest_timeout_sec
	var headers := PackedStringArray([
		"Accept: application/json",
		"User-Agent: civ192-client/%s" % CURRENT_CLIENT_VERSION,
	])
	var err := _manifest_request.request(_server_manifest_url, headers)
	if err != OK:
		_beacon_data["server_manifest_error"] = "failed to initiate server manifest request (%d)" % err
		_start_manifest_check()


func _start_manifest_check() -> void:
	_check_stage = CheckStage.RELEASE_MANIFEST
	_active_manifest_url = _manifest_url
	_manifest_request.timeout = manifest_timeout_sec
	var target_url := apply_mirror_prefix(_manifest_url, _active_mirror_prefix)
	var headers := PackedStringArray([
		"Accept: application/json",
		"User-Agent: civ192-client/%s" % CURRENT_CLIENT_VERSION,
	])
	var err := _manifest_request.request(target_url, headers)
	if err != OK:
		if _manifest_url != DEFAULT_GITHUB_MANIFEST_URL:
			_manifest_url = DEFAULT_GITHUB_MANIFEST_URL
			_start_manifest_check()
			return
		_start_github_api_fallback()


func _start_github_api_fallback() -> void:
	_check_stage = CheckStage.GITHUB_API_FALLBACK
	_active_manifest_url = DEFAULT_GITHUB_API_LATEST_URL
	_manifest_request.timeout = manifest_timeout_sec
	var headers := PackedStringArray([
		"Accept: application/vnd.github+json",
		"User-Agent: civ192-client/%s" % CURRENT_CLIENT_VERSION,
	])
	var err := _manifest_request.request(DEFAULT_GITHUB_API_LATEST_URL, headers)
	if err != OK:
		_finalize_check_failure("failed to initiate GitHub API fallback request (%d)" % err, "github_api_fallback")


func _on_manifest_request_completed(
	result: int,
	response_code: int,
	_headers: PackedStringArray,
	body: PackedByteArray
) -> void:
	if _check_stage == CheckStage.SERVER_MANIFEST:
		if result == HTTPRequest.RESULT_SUCCESS and response_code == 200:
			var parsed_srv: Variant = JSON.parse_string(body.get_string_from_utf8())
			if parsed_srv is Dictionary:
				_finalize_from_manifest(parsed_srv as Dictionary, "server_manifest", _server_manifest_url)
				return
			_beacon_data["server_manifest_error"] = "invalid JSON in server-hosted release-manifest.json"
		else:
			_beacon_data["server_manifest_error"] = "server manifest request failed (result=%d, status=%d)" % [result, response_code]
		# Server does not host /updates/ or failed to serve it: fall back to GitHub Releases CDN.
		_start_manifest_check()
		return

	if _check_stage == CheckStage.RELEASE_MANIFEST:
		if result == HTTPRequest.RESULT_SUCCESS and response_code == 200:
			var parsed: Variant = JSON.parse_string(body.get_string_from_utf8())
			if parsed is Dictionary:
				_finalize_from_manifest(parsed as Dictionary, "release_manifest", _manifest_url)
				return
			if _manifest_url != DEFAULT_GITHUB_MANIFEST_URL:
				_manifest_url = DEFAULT_GITHUB_MANIFEST_URL
				_start_manifest_check()
				return
			_finalize_check_failure("invalid JSON in release-manifest.json", "release_manifest")
			return
		if _manifest_url != DEFAULT_GITHUB_MANIFEST_URL:
			_manifest_url = DEFAULT_GITHUB_MANIFEST_URL
			_start_manifest_check()
			return
		if response_code == 404:
			_start_github_api_fallback()
			return
		_finalize_check_failure(
			"release-manifest.json request failed (result=%d, status=%d)" % [result, response_code],
			"release_manifest"
		)
		return

	if _check_stage == CheckStage.GITHUB_API_FALLBACK:
		if result == HTTPRequest.RESULT_SUCCESS and response_code == 200:
			var parsed_api: Variant = JSON.parse_string(body.get_string_from_utf8())
			if parsed_api is Dictionary:
				_finalize_from_github_api(parsed_api as Dictionary)
				return
			_finalize_check_failure("invalid JSON from GitHub Releases API", "github_api_fallback")
			return
		_finalize_check_failure(
			"GitHub Releases API request failed (result=%d, status=%d)" % [result, response_code],
			"github_api_fallback"
		)


func _finalize_from_manifest(data: Dictionary, source: String, manifest_base_url: String) -> void:
	_check_stage = CheckStage.IDLE
	var latest_version := str(data.get("version", data.get("latest_version", data.get("tag_name", "")))).strip_edges()
	var release_notes := str(data.get("release_notes", data.get("notes", data.get("body", ""))))
	var manifest_protocol := int(data.get("protocol_version", _beacon_data.get("server_protocol_version", CURRENT_PROTOCOL_VERSION)))
	var server_protocol := maxi(int(_beacon_data.get("server_protocol_version", CURRENT_PROTOCOL_VERSION)), manifest_protocol)
	var min_client := str(_beacon_data.get("min_compatible_client_version", data.get("min_compatible_client_version", ""))).strip_edges()

	var platform_key := detect_platform_asset_key()
	var asset_info := _extract_asset_from_manifest(data, platform_key)
	var raw_download_url := str(asset_info.get("url", "")).strip_edges()
	var resolved_download_url := resolve_relative_url(manifest_base_url, raw_download_url)
	var download_url := apply_mirror_prefix(resolved_download_url, _active_mirror_prefix)
	var expected_sha256 := _normalize_sha256(str(asset_info.get("sha256", "")))
	var asset_filename := str(asset_info.get("filename", default_asset_filename_for_platform(platform_key)))

	_emit_check_result(
		latest_version,
		server_protocol,
		min_client,
		download_url,
		expected_sha256,
		asset_filename,
		release_notes,
		source
	)


func _finalize_from_github_api(data: Dictionary) -> void:
	_check_stage = CheckStage.IDLE
	var latest_version := str(data.get("tag_name", "")).strip_edges()
	var release_notes := str(data.get("body", ""))
	var server_protocol := int(_beacon_data.get("server_protocol_version", CURRENT_PROTOCOL_VERSION))
	var min_client := str(_beacon_data.get("min_compatible_client_version", "")).strip_edges()

	var platform_key := detect_platform_asset_key()
	var asset_info := _extract_asset_from_github_api(data, platform_key)
	var download_url := apply_mirror_prefix(str(asset_info.get("url", "")), _active_mirror_prefix)
	var expected_sha256 := _normalize_sha256(str(asset_info.get("sha256", "")))
	var asset_filename := str(asset_info.get("filename", default_asset_filename_for_platform(platform_key)))

	_emit_check_result(
		latest_version,
		server_protocol,
		min_client,
		download_url,
		expected_sha256,
		asset_filename,
		release_notes,
		"github_api_fallback"
	)


func _emit_check_result(
	latest_version: String,
	server_protocol: int,
	min_client_version: String,
	download_url: String,
	expected_sha256: String,
	asset_filename: String,
	release_notes: String,
	source: String
) -> void:
	var mandatory := server_protocol > CURRENT_PROTOCOL_VERSION
	if not min_client_version.is_empty() and compare_semver(CURRENT_CLIENT_VERSION, min_client_version) < 0:
		mandatory = true

	var newer_available := false
	if not latest_version.is_empty():
		newer_available = compare_semver(latest_version, CURRENT_CLIENT_VERSION) > 0
	var has_update := newer_available or mandatory

	var result := {
		"ok": true,
		"update_available": has_update,
		"current_version": CURRENT_CLIENT_VERSION,
		"latest_version": latest_version,
		"current_protocol_version": CURRENT_PROTOCOL_VERSION,
		"server_protocol_version": server_protocol,
		"min_compatible_client_version": min_client_version,
		"mandatory_protocol_upgrade": mandatory,
		"platform_key": detect_platform_asset_key(),
		"asset_filename": asset_filename,
		"download_url": download_url,
		"expected_sha256": expected_sha256,
		"release_notes": release_notes,
		"mirror_prefix": _active_mirror_prefix,
		"source": source,
		"beacon": _beacon_data.duplicate(true),
		"error": "",
	}

	update_check_completed.emit(result)
	if has_update:
		update_available.emit(latest_version, mandatory, download_url, expected_sha256, release_notes)


func _finalize_check_failure(reason: String, source: String) -> void:
	_check_stage = CheckStage.IDLE
	var server_protocol := int(_beacon_data.get("server_protocol_version", CURRENT_PROTOCOL_VERSION))
	var min_client := str(_beacon_data.get("min_compatible_client_version", "")).strip_edges()
	var mandatory := server_protocol > CURRENT_PROTOCOL_VERSION
	if not min_client.is_empty() and compare_semver(CURRENT_CLIENT_VERSION, min_client) < 0:
		mandatory = true

	var result := {
		"ok": false,
		"update_available": mandatory,
		"current_version": CURRENT_CLIENT_VERSION,
		"latest_version": str(_beacon_data.get("server_latest_client_version", "")),
		"current_protocol_version": CURRENT_PROTOCOL_VERSION,
		"server_protocol_version": server_protocol,
		"min_compatible_client_version": min_client,
		"mandatory_protocol_upgrade": mandatory,
		"platform_key": detect_platform_asset_key(),
		"asset_filename": default_asset_filename_for_platform(detect_platform_asset_key()),
		"download_url": "",
		"expected_sha256": "",
		"release_notes": "",
		"mirror_prefix": _active_mirror_prefix,
		"source": source,
		"beacon": _beacon_data.duplicate(true),
		"error": reason,
	}
	update_check_completed.emit(result)
	update_failed.emit(reason)


## Downloads the target archive non-blockingly into `user://updates` and verifies
## its SHA-256 digest in 64 KB chunks using `HashingContext`.
func download_and_verify_update(download_url: String, expected_sha256: String, filename: String = "") -> Error:
	_ensure_http_nodes()
	if _is_downloading:
		return ERR_BUSY

	var clean_url := download_url.strip_edges()
	if clean_url.is_empty():
		update_failed.emit("empty update download URL")
		return ERR_INVALID_PARAMETER

	var resolve_base := _active_manifest_url if not _active_manifest_url.is_empty() else _server_origin
	clean_url = resolve_relative_url(resolve_base, clean_url)

	var safe_filename := filename.strip_edges().replace("\\", "/").get_file()
	if safe_filename.is_empty():
		safe_filename = clean_url.get_slice("?", 0).replace("\\", "/").get_file()
	if safe_filename.is_empty():
		safe_filename = default_asset_filename_for_platform(detect_platform_asset_key())

	var abs_dir := ProjectSettings.globalize_path(UPDATE_DIR_PATH)
	var mkdir_err := DirAccess.make_dir_recursive_absolute(abs_dir)
	if mkdir_err != OK and mkdir_err != ERR_ALREADY_EXISTS:
		update_failed.emit("failed to create update directory (%d)" % mkdir_err)
		return mkdir_err

	_download_target_user_path = UPDATE_DIR_PATH.path_join(safe_filename)
	_download_target_abs_path = ProjectSettings.globalize_path(_download_target_user_path)
	_download_expected_sha256 = _normalize_sha256(expected_sha256)
	_last_bytes_downloaded = -1

	if FileAccess.file_exists(_download_target_abs_path):
		DirAccess.remove_absolute(_download_target_abs_path)

	_download_request.download_file = _download_target_abs_path
	_download_request.timeout = download_timeout_sec
	var headers := PackedStringArray([
		"User-Agent: civ192-client/%s" % CURRENT_CLIENT_VERSION,
	])
	var req_err := _download_request.request(clean_url, headers)
	if req_err != OK:
		update_failed.emit("failed to start update download (%d)" % req_err)
		return req_err

	_is_downloading = true
	return OK


func _on_download_request_completed(
	result: int,
	response_code: int,
	_headers: PackedStringArray,
	_body: PackedByteArray
) -> void:
	_is_downloading = false
	if _download_request != null:
		var final_downloaded: int = _download_request.get_downloaded_bytes()
		var final_total: int = _download_request.get_body_size()
		if final_downloaded > 0:
			update_download_progress.emit(final_downloaded, final_total)

	if result != HTTPRequest.RESULT_SUCCESS or response_code != 200:
		if not _download_target_abs_path.is_empty() and FileAccess.file_exists(_download_target_abs_path):
			DirAccess.remove_absolute(_download_target_abs_path)
		update_failed.emit("update download failed (result=%d, status=%d)" % [result, response_code])
		return

	var actual_sha256 := compute_file_sha256(_download_target_abs_path)
	if actual_sha256.is_empty():
		if FileAccess.file_exists(_download_target_abs_path):
			DirAccess.remove_absolute(_download_target_abs_path)
		update_failed.emit("failed to compute SHA-256 digest of downloaded archive")
		return

	if not _download_expected_sha256.is_empty() and actual_sha256.to_lower() != _download_expected_sha256.to_lower():
		DirAccess.remove_absolute(_download_target_abs_path)
		update_failed.emit("SHA-256 verification mismatch")
		return

	update_verified_ready.emit(_download_target_user_path, actual_sha256)


## Stages or reveals a verified update archive for installation.
## On Windows, writes a post-exit staging script (`apply_update.ps1`) beside the `.zip`
## and opens the updates directory. On macOS, opens the verified `.dmg`.
func apply_or_reveal_verified_update(local_archive_path: String) -> Error:
	var abs_archive := ProjectSettings.globalize_path(local_archive_path)
	if abs_archive.is_empty() or not FileAccess.file_exists(abs_archive):
		update_failed.emit("verified update archive not found")
		return ERR_FILE_NOT_FOUND

	var os_name := OS.get_name()
	if os_name == "Windows":
		var updates_dir := abs_archive.get_base_dir()
		var script_path := updates_dir.path_join("apply_update.ps1")
		var install_dir := OS.get_executable_path().get_base_dir()
		var ps_content := _build_windows_apply_script(abs_archive, install_dir, OS.get_process_id())
		var f := FileAccess.open(script_path, FileAccess.WRITE)
		if f == null:
			var open_err := FileAccess.get_open_error()
			update_failed.emit("failed to write Windows apply_update.ps1 (%d)" % open_err)
			return open_err
		f.store_string(ps_content)
		f.flush()
		f.close()
		return OS.shell_open(updates_dir)

	if os_name == "macOS":
		return OS.shell_open(abs_archive)

	return OS.shell_open(abs_archive.get_base_dir())


static func _build_windows_apply_script(zip_path: String, install_dir: String, wait_pid: int) -> String:
	var esc_zip := zip_path.replace("'", "''")
	var esc_dir := install_dir.replace("'", "''")
	var lines := PackedStringArray([
		"param(",
		"    [string]$ArchivePath = '%s'," % esc_zip,
		"    [string]$InstallDir = '%s'," % esc_dir,
		"    [int]$WaitPid = %d" % wait_pid,
		")",
		"$ErrorActionPreference = 'Stop'",
		"if ($WaitPid -gt 0) {",
		"    while (Get-Process -Id $WaitPid -ErrorAction SilentlyContinue) {",
		"        Start-Sleep -Milliseconds 300",
		"    }",
		"}",
		"$StageDir = Join-Path ([System.IO.Path]::GetDirectoryName($ArchivePath)) '_civ192_stage'",
		"if (Test-Path -LiteralPath $StageDir) {",
		"    Remove-Item -LiteralPath $StageDir -Recurse -Force",
		"}",
		"Expand-Archive -LiteralPath $ArchivePath -DestinationPath $StageDir -Force",
		"Copy-Item -Path (Join-Path $StageDir '*') -Destination $InstallDir -Recurse -Force",
		"Remove-Item -LiteralPath $StageDir -Recurse -Force",
		"Write-Output 'civ-192 client update applied successfully.'",
	])
	return "\r\n".join(lines) + "\r\n"


## Computes the lowercase hex SHA-256 digest of a file in 64 KB chunks.
static func compute_file_sha256(path: String) -> String:
	var abs_path := ProjectSettings.globalize_path(path)
	var file := FileAccess.open(abs_path, FileAccess.READ)
	if file == null:
		return ""

	var ctx := HashingContext.new()
	var start_err := ctx.start(HashingContext.HASH_SHA256)
	if start_err != OK:
		return ""

	while not file.eof_reached():
		var chunk := file.get_buffer(HASH_CHUNK_BYTES)
		if chunk.size() > 0:
			ctx.update(chunk)

	file.close()
	var digest: PackedByteArray = ctx.finish()
	return digest.hex_encode().to_lower()


## Compares two SemVer strings (stripping leading `v`/`V` and pre-release/build suffixes).
## Returns -1 if `a < b`, 0 if `a == b`, 1 if `a > b`.
static func compare_semver(a: String, b: String) -> int:
	var va := _parse_semver(a)
	var vb := _parse_semver(b)
	for i in range(3):
		if va[i] < vb[i]:
			return -1
		if va[i] > vb[i]:
			return 1
	return 0


static func _parse_semver(version: String) -> PackedInt32Array:
	var out := PackedInt32Array([0, 0, 0])
	var s := version.strip_edges()
	if s.begins_with("v") or s.begins_with("V"):
		s = s.substr(1)
	var plus_idx := s.find("+")
	if plus_idx != -1:
		s = s.substr(0, plus_idx)
	var dash_idx := s.find("-")
	if dash_idx != -1:
		s = s.substr(0, dash_idx)
	var parts := s.split(".")
	for i in range(mini(parts.size(), 3)):
		out[i] = maxi(parts[i].to_int(), 0)
	return out


## Maps `OS.get_name()` to the canonical release asset platform key.
static func detect_platform_asset_key() -> String:
	match OS.get_name():
		"Windows":
			return "windows-x86_64"
		"macOS":
			return "macos-universal"
		"Linux", "FreeBSD", "NetBSD", "OpenBSD", "BSD":
			return "linux-x86_64"
		_:
			return OS.get_name().to_lower()


static func default_asset_filename_for_platform(platform_key: String) -> String:
	match platform_key:
		"windows-x86_64":
			return "civ192-client-windows-x86_64.zip"
		"macos-universal":
			return "civ192-client-macos-universal.dmg"
		"linux-x86_64":
			return "civ192-client-linux-x86_64.tar.gz"
		_:
			return "civ192-client-%s.zip" % platform_key


## Converts a WebSocket or HTTP server URL into its HTTP/HTTPS origin (no trailing slash).
static func derive_server_origin(server_ws_or_http_url: String) -> String:
	var raw := server_ws_or_http_url.strip_edges()
	if raw.is_empty():
		return ""

	var converted := raw
	if converted.begins_with("wss://"):
		converted = "https://" + converted.substr(6)
	elif converted.begins_with("ws://"):
		converted = "http://" + converted.substr(5)
	elif not converted.begins_with("https://") and not converted.begins_with("http://"):
		return ""

	var scheme_end := converted.find("://")
	if scheme_end == -1:
		return ""
	var after_scheme := scheme_end + 3
	var cut := converted.length()
	for sep in ["/", "?", "#"]:
		var idx := converted.find(sep, after_scheme)
		if idx != -1 and idx < cut:
			cut = idx
	if cut <= after_scheme:
		return ""
	return converted.substr(0, cut)


## Converts a WebSocket or HTTP server URL into its `/api/version` relay beacon URL.
static func derive_version_beacon_url(server_ws_or_http_url: String) -> String:
	var origin := derive_server_origin(server_ws_or_http_url)
	if origin.is_empty():
		return ""
	return origin + "/api/version"


## Resolves a relative manifest or asset URL against a base HTTP/HTTPS/WS/WSS URL or origin.
static func resolve_relative_url(base_url_or_origin: String, target_url: String) -> String:
	var target := target_url.strip_edges()
	if target.is_empty():
		return ""
	if target.begins_with("https://") or target.begins_with("http://"):
		return target

	var origin := derive_server_origin(base_url_or_origin)
	if origin.is_empty():
		return target

	if target.begins_with("//"):
		var scheme_idx := origin.find("://")
		var scheme := origin.substr(0, scheme_idx) if scheme_idx != -1 else "https"
		return scheme + ":" + target

	if target.begins_with("/"):
		return origin + target

	var normalized := base_url_or_origin.strip_edges()
	if normalized.begins_with("wss://"):
		normalized = "https://" + normalized.substr(6)
	elif normalized.begins_with("ws://"):
		normalized = "http://" + normalized.substr(5)
	var cut := normalized.length()
	for sep in ["?", "#"]:
		var q_idx := normalized.find(sep)
		if q_idx != -1 and q_idx < cut:
			cut = q_idx
	normalized = normalized.substr(0, cut)
	var after_scheme := normalized.find("://")
	if after_scheme != -1:
		var last_slash := normalized.rfind("/")
		if last_slash > after_scheme + 2:
			return normalized.substr(0, last_slash + 1) + target
	return origin + "/" + target


static func apply_mirror_prefix(target_url: String, prefix: String) -> String:
	var url := target_url.strip_edges()
	var p := prefix.strip_edges()
	if url.is_empty() or p.is_empty():
		return url
	if url.begins_with(p):
		return url
	if not url.begins_with("https://github.com/") and not url.begins_with("https://objects.githubusercontent.com/"):
		return url
	if p.ends_with("/") or p.ends_with("="):
		return p + url
	return p + "/" + url


static func _normalize_sha256(raw: String) -> String:
	var s := raw.strip_edges().to_lower()
	if s.begins_with("sha256:"):
		s = s.substr(7).strip_edges()
	return s


static func _extract_asset_from_manifest(data: Dictionary, platform_key: String) -> Dictionary:
	var default_name := default_asset_filename_for_platform(platform_key)
	var assets: Variant = data.get("assets", {})
	if assets is Dictionary:
		var ad := assets as Dictionary
		if ad.has(platform_key) and ad[platform_key] is Dictionary:
			var entry := ad[platform_key] as Dictionary
			return {
				"url": str(entry.get("url", entry.get("download_url", entry.get("browser_download_url", "")))),
				"sha256": str(entry.get("sha256", entry.get("digest", ""))),
				"filename": str(entry.get("filename", entry.get("name", default_name))),
			}
	elif assets is Array:
		for item in (assets as Array):
			if not (item is Dictionary):
				continue
			var entry_d := item as Dictionary
			var entry_platform := str(entry_d.get("platform", "")).to_lower()
			var entry_name := str(entry_d.get("filename", entry_d.get("name", "")))
			if entry_platform == platform_key or entry_name == default_name or (entry_name.contains("client") and entry_name.contains(platform_key)):
				return {
					"url": str(entry_d.get("url", entry_d.get("download_url", entry_d.get("browser_download_url", "")))),
					"sha256": str(entry_d.get("sha256", entry_d.get("digest", ""))),
					"filename": entry_name if not entry_name.is_empty() else default_name,
				}
	return {
		"url": "",
		"sha256": "",
		"filename": default_name,
	}


static func _extract_asset_from_github_api(data: Dictionary, platform_key: String) -> Dictionary:
	var default_name := default_asset_filename_for_platform(platform_key)
	var assets: Variant = data.get("assets", [])
	if assets is Array:
		for item in (assets as Array):
			if not (item is Dictionary):
				continue
			var entry := item as Dictionary
			var name := str(entry.get("name", ""))
			if name == default_name or (name.contains("client") and name.contains(platform_key)):
				return {
					"url": str(entry.get("browser_download_url", "")),
					"sha256": str(entry.get("digest", entry.get("sha256", ""))),
					"filename": name if not name.is_empty() else default_name,
				}
	return {
		"url": "",
		"sha256": "",
		"filename": default_name,
	}
