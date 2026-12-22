#!/usr/bin/env bash
# COSM-TAGG OSS source staging helper (development host only).
# Does not build, execute downloaded code, fetch model/dictionary assets, or change COSM-TAGG.
set -Eeuo pipefail

ROOT="${COSM_DEV_SUPPORT:-/mnt/thpdoc/dev_support}"
GROUP="core"
DRY_RUN=false

usage() {
  cat <<'EOF'
Usage: bash scripts/import_oss_to_dev_support.sh [--group core|pdf|japanese|compare] [--dry-run]
Targets /mnt/thpdoc/dev_support/oss-sources by default.
core:     charabia, vibrato, rs-keyword-tools, yake-rust, strsim-rs
pdf:      pdf_oxide
japanese: lindera
compare:  vaporetto
This script never updates or replaces an existing checkout.
EOF
}

while (($#)); do
  case "$1" in
    --group)
      if (( $# < 2 )) || [[ -z "${2:-}" ]]; then
        echo "Missing argument for --group" >&2
        usage >&2
        exit 2
      fi
      GROUP="$2"
      shift 2
      ;;
    --dry-run) DRY_RUN=true; shift ;;
    --help|-h) usage; exit 0 ;;
    *) echo "Unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done
case "$GROUP" in core|pdf|japanese|compare) ;; *) echo "Invalid group: $GROUP" >&2; exit 2;; esac
if [[ ! -d "$ROOT" ]]; then
  echo "BLOCKED: development support root missing: $ROOT" >&2
  exit 2
fi
if ! command -v git >/dev/null 2>&1; then
  echo "BLOCKED: git command unavailable" >&2
  exit 2
fi
if [[ -L "$ROOT/oss-sources" ]]; then
  echo "BLOCKED: oss-sources is a symlink; resolve manually first" >&2
  exit 2
fi
BASE="$ROOT/oss-sources"
MANIFEST="$BASE/OSS_SOURCE_MANIFEST.tsv"

REPOS=()
case "$GROUP" in
  core)
    REPOS=(
      "meilisearch/charabia"
      "daac-tools/vibrato"
      "akitenkrad/rs-keyword-tools"
      "quesurifn/yake-rust"
      "rapidfuzz/strsim-rs"
    ) ;;
  pdf) REPOS=("yfedoseev/pdf_oxide") ;;
  japanese) REPOS=("lindera/lindera") ;;
  compare) REPOS=("daac-tools/vaporetto") ;;
esac

for repo in "${REPOS[@]}"; do
  name="${repo##*/}"
  if [[ -e "$BASE/$name" || -L "$BASE/$name" ]]; then
    printf 'SKIP existing (will not update/reset): %s\n' "$BASE/$name"
    continue
  fi
  printf '%s %s => %s\n' "$(if "$DRY_RUN"; then echo PLAN; else echo FETCH; fi)" "$repo" "$BASE/$name"
done
if "$DRY_RUN"; then exit 0; fi

if [[ -L "$BASE" ]]; then
  echo "BLOCKED: suspicious target symlink $BASE" >&2
  exit 2
fi
mkdir -p -- "$BASE"
if [[ -L "$BASE" || ! -d "$BASE" ]]; then
  echo "BLOCKED: suspicious target directory $BASE" >&2
  exit 2
fi

# No registry update until a source checkout is complete.
if [[ ! -e "$MANIFEST" ]]; then
  printf 'upstream_url\tcommit_sha\tlocal_path\tlicense_files\n' > "$MANIFEST"
fi

for repo in "${REPOS[@]}"; do
  name="${repo##*/}"
  dest="$BASE/$name"
  if [[ -e "$dest" || -L "$dest" ]]; then
    printf 'SKIP existing: %s\n' "$dest"
    continue
  fi

  # Create a private temporary checkout *within the destination filesystem*.
  tmp="$(mktemp -d "$BASE/.import-$name.XXXXXXXX")"
  ok=false
  url="https://github.com/$repo.git"
  printf 'FETCH %s\n' "$url"
  if GIT_LFS_SKIP_SMUDGE=1 git -c protocol.version=2 -c core.hooksPath=/dev/null \
       clone --no-tags --depth 1 --single-branch --filter=blob:none "$url" "$tmp/source"; then
    sha="$(git -C "$tmp/source" rev-parse --verify HEAD)"
    case "$sha" in
      *[!0-9a-f]*|'') echo "BLOCKED: invalid SHA for $repo" >&2 ;;
      *)
        if [[ "${#sha}" != 40 && "${#sha}" != 64 ]]; then
          echo "BLOCKED: unexpected SHA length for $repo" >&2
        else
          git -C "$tmp/source" checkout --detach "$sha" >/dev/null
          if [[ ! -e "$dest" && ! -L "$dest" ]]; then
            # mv -T -n protects existing checkout if another process created it.
            if mv -T -n "$tmp/source" "$dest" 2>/dev/null; then
              if [[ -d "$dest/.git" ]]; then
                licenses="$(find "$dest" -maxdepth 2 -path "$dest/.git" -prune -o -type f \
                  \( -iname 'LICENSE*' -o -iname 'COPYING*' -o -iname 'NOTICE*' \) \
                  -printf '%P\n' | LC_ALL=C sort | paste -sd, -)"
                # Reject tabs/newlines in manifest fields to keep TSV intact.
                clean_licenses="${licenses//$'\t'/ }"
                clean_licenses="${clean_licenses//$'\n'/ }"
                if command -v flock >/dev/null 2>&1; then
                  {
                    flock 9
                    if ! grep -Fqx "$(printf '%s\t%s\t%s\t%s' "$url" "$sha" "$dest" "${clean_licenses:-NOT_FOUND_VERIFY_MANUALLY}")" "$MANIFEST"; then
                      printf '%s\t%s\t%s\t%s\n' "$url" "$sha" "$dest" "${clean_licenses:-NOT_FOUND_VERIFY_MANUALLY}" >> "$MANIFEST"
                    fi
                  } 9>>"$MANIFEST"
                else
                  printf '%s\t%s\t%s\t%s\n' "$url" "$sha" "$dest" "${clean_licenses:-NOT_FOUND_VERIFY_MANUALLY}" >> "$MANIFEST"
                fi
                printf 'STAGED %s @ %s (license: %s)\n' "$name" "$sha" "${clean_licenses:-NOT_FOUND}"
                ok=true
              fi
            elif [[ -e "$dest" || -L "$dest" ]]; then
              printf 'SKIP existing (created concurrently): %s\n' "$dest"
              ok=true
            fi
          fi
        fi
        ;;
    esac
  fi
  rm -rf -- "$tmp"
  if [[ "$ok" != true ]]; then
    echo "BLOCKED importing $repo; inspect target and available space, do not overwrite." >&2
    exit 1
  fi
done

cat <<'EOF'
SOURCE STAGING FINISHED.
NOT YET VERIFIED: each exact revision's license terms, transitive crates,
dictionary/model rights, binary size, PoC results and compatibility.
Do not commit new dependencies into COSM-TAGG without the adoption gate.
EOF
