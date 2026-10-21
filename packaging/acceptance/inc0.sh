#!/bin/bash
# Increment 0's acceptance test, run as root INSIDE a throwaway guest.
#
# 20-increments/inc-0-walking-skeleton "Done when":
#   * `sudo apt install ./symbiot*.deb` on a clean VM, then opening the App,
#     shows live process starts within 2 minutes.
#   * `symbiot status` is green and `symbiot events tail` streams the same
#     events.
#
# The App is a GUI and cannot run here, so what is checked is the data path the
# App consumes — the tool API socket, which is the same thing agent-client
# reads. The GUI half is covered by app/src/dev/bridge-check.ts against a live
# Agent.
set -u

PASS=0; FAIL=0; NOTED=0
say()  { echo "ACCEPT_LOG $*"; }
mark() {
  case "$1" in ok) PASS=$((PASS+1));; no) FAIL=$((FAIL+1));; *) NOTED=$((NOTED+1));; esac
  echo "ACCEPT_CHECK $(printf '%-4s' "$1") $2 — $3"
}

say "kernel $(uname -r), $(. /etc/os-release; echo "$PRETTY_NAME")"

# ---------------------------------------------------------------- 1. install
export DEBIAN_FRONTEND=noninteractive
GUEST_GLIBC=$(ldd --version | head -1 | grep -oE '[0-9]+\.[0-9]+$')
NEED_GLIBC=$(dpkg-deb -f /root/symbiot.deb Depends \
             | grep -oE 'libc6 \(>= [0-9.]+\)' | grep -oE '[0-9]+\.[0-9]+')
say "guest glibc $GUEST_GLIBC, package needs >= ${NEED_GLIBC:-unstated}"

# Decide BEFORE installing whether this image can run the binaries at all,
# rather than pattern-matching apt's prose afterwards. apt -qq hides the
# dependency explanation, and a test that greps an installer's wording reports
# a mystery when the wording changes.
runnable=yes
if [ -n "$NEED_GLIBC" ]; then
  if [ "$(printf '%s\n%s\n' "$NEED_GLIBC" "$GUEST_GLIBC" | sort -V | head -1)" \
       != "$NEED_GLIBC" ]; then
    runnable=no
  fi
else
  mark no "the package states a libc6 version" \
       "Depends has no version, so apt would install onto a system it cannot run on"
fi

if [ "$runnable" = "no" ]; then
  # Refusing is CORRECT here. Installing anyway and leaving every binary dying
  # on a missing symbol is the bug, and it is what happened before Depends
  # carried a version.
  if apt-get install -y /root/symbiot.deb >/tmp/install.log 2>&1; then
    mark no "the package refuses a system with glibc too old" \
         "it INSTALLED on glibc $GUEST_GLIBC while needing $NEED_GLIBC"
  else
    mark ok "the package refuses a system with glibc too old" \
         "glibc $GUEST_GLIBC < $NEED_GLIBC — correct, the binaries could not run"
    say "unmet: $(grep -iE 'libc6|Depends' /tmp/install.log | head -2 | tr '\n' '|' | cut -c1-200)"
  fi
  say "SKIPPING the rest: this image cannot run these binaries."
  say "the spec's acceptance VM is Ubuntu 24.04. To install on Debian 12 or"
  say "Ubuntu 22.04, build against the oldest supported glibc, or musl-static."
  echo "ACCEPT_SUMMARY {\"kernel\":\"$(uname -r)\",\"pass\":$PASS,\"fail\":$FAIL,\"noted\":$NOTED,\"skipped\":\"guest glibc $GUEST_GLIBC < required $NEED_GLIBC\"}"
  echo "ACCEPT_DONE"
  exit 0
fi

if apt-get install -y -qq /root/symbiot.deb >/tmp/install.log 2>&1; then
  mark ok "the package installs with apt" "no prompts, exit 0"
else
  mark no "the package installs with apt" "$(tail -3 /tmp/install.log | tr '\n' ' ' | cut -c1-200)"
  echo "ACCEPT_DONE"; exit 1
fi

# behaviour 1: group, directories
getent group symbiot >/dev/null \
  && mark ok "group symbiot is created" "gid $(getent group symbiot | cut -d: -f3)" \
  || mark no "group symbiot is created" "absent"

for d in /etc/symbiot /var/lib/symbiot; do
  [ -d "$d" ] && mark ok "$d exists" "mode $(stat -c %a "$d")" \
               || mark no "$d exists" "missing"
done
[ "$(stat -c %a /var/lib/symbiot)" = "700" ] \
  && mark ok "/var/lib/symbiot is 0700" "the store and key live there" \
  || mark no "/var/lib/symbiot is 0700" "it is $(stat -c %a /var/lib/symbiot)"

# ---------------------------------------------------------- 2. the service
# behaviour 1: enabled and started. Type=notify means "active" proves
# process-and-privileges behaviour 7 — READY=1 is only sent once the socket is
# listening, so systemd would otherwise still be in "activating".
sleep 3
systemctl is-enabled symbiotd >/dev/null 2>&1 \
  && mark ok "symbiotd.service is enabled" "" \
  || mark no "symbiotd.service is enabled" "$(systemctl is-enabled symbiotd 2>&1)"

state=$(systemctl is-active symbiotd 2>&1)
if [ "$state" = "active" ]; then
  mark ok "symbiotd.service is active" "Type=notify, so READY=1 arrived (behaviour 7)"
else
  mark no "symbiotd.service is active" "state=$state; $(journalctl -u symbiotd -n 5 --no-pager 2>&1 | tr '\n' ' ' | cut -c1-250)"
fi

# behaviour 1 of local-socket-server: 0660 root:symbiot
SOCK=/run/symbiot/symbiotd.sock
if [ -S "$SOCK" ]; then
  perm=$(stat -c '%a %U %G' "$SOCK")
  [ "$perm" = "660 root symbiot" ] \
    && mark ok "the socket is 0660 root:symbiot" "$perm" \
    || mark no "the socket is 0660 root:symbiot" "$perm"
else
  mark no "the socket exists" "$SOCK is missing"
fi

# ---------------------------------------------------------- 3. symbiot status
out=$(symbiot status 2>&1)
if echo "$out" | grep -q "is protecting this machine"; then
  mark ok "symbiot status is green" "$(echo "$out" | head -1)"
else
  mark no "symbiot status is green" "$(echo "$out" | tr '\n' ' ' | cut -c1-200)"
fi
# Require output as well as a budget: `-le 15` passed vacuously at 0 lines when
# the binary could not even start, which is a check that reports ok for a
# command that did not run.
lines=$(symbiot status 2>/dev/null | wc -l)
if [ "$lines" -ge 1 ] && [ "$lines" -le 15 ]; then
  mark ok "status fits the 15-line budget" "$lines lines"
else
  mark no "status fits the 15-line budget" "$lines lines (0 means it did not run)"
fi

symbiot status --json 2>/dev/null | grep -q '"capture":"capturing"' \
  && mark ok "status --json is the contract shape" "capture=capturing" \
  || mark no "status --json is the contract shape" "$(symbiot status --json 2>&1 | cut -c1-120)"

# ------------------------------------------------- 4. D-071: a NON-ROOT user
# S10 found `symbiot status` told every non-root user "not protecting this
# machine" because /var/lib/symbiot is 0700 root. D-071 moved status onto the
# socket. This is the check that would have caught it.
useradd -m -s /bin/bash alice 2>/dev/null
usermod -aG symbiot alice 2>/dev/null
out=$(su - alice -c 'symbiot status' 2>&1)
if echo "$out" | grep -q "is protecting this machine"; then
  mark ok "a non-root user in group symbiot sees the real status (D-071)" "via the socket, not the files"
else
  mark no "a non-root user in group symbiot sees the real status (D-071)" "$(echo "$out" | tr '\n' ' ' | cut -c1-200)"
fi

# And behaviour 9's plain fix for someone NOT in the group.
useradd -m -s /bin/bash bob 2>/dev/null
out=$(su - bob -c 'symbiot status' 2>&1)
if echo "$out" | grep -qi 'usermod -aG symbiot'; then
  mark ok "a user outside the group gets the plain fix" "names usermod and the log-out step"
else
  mark no "a user outside the group gets the plain fix" "$(echo "$out" | tr '\n' ' ' | cut -c1-200)"
fi

# ---------------------------------------------------------- 5. symbiot doctor
if symbiot doctor >/tmp/doctor.log 2>&1; then
  mark ok "symbiot doctor passes on a supported machine" "$(grep -c '  ok' /tmp/doctor.log) checks ok"
else
  mark no "symbiot doctor passes" "$(grep FAIL /tmp/doctor.log | tr '\n' ' ' | cut -c1-200)"
fi

# ------------------------------------------------- 6. events flow end to end
# The "Done when" clause: live process starts within 2 minutes.
( for i in 1 2 3 4 5 6; do /bin/sleep 2; done ) &
timeout 25 symbiot events tail >/tmp/tail.log 2>&1
n=$(grep -c PROCESS /tmp/tail.log 2>/dev/null || true)
if [ "${n:-0}" -ge 1 ]; then
  mark ok "symbiot events tail streams live process events" "$n process lines in 25 s"
  say "first lines: $(head -2 /tmp/tail.log | tr '\n' '|')"
else
  mark no "symbiot events tail streams live process events" "$(head -3 /tmp/tail.log | tr '\n' ' ' | cut -c1-200)"
fi
grep -q 'AGENT' /tmp/tail.log && say "agent/start was in the stream too"

eps=$(symbiot status --json 2>/dev/null | sed -n 's/.*"events_per_sec":\([0-9.]*\).*/\1/p')
say "status reports events_per_sec=$eps"

# --------------------------------------------- 7. the hardening, measured
# S10 measured the unit this spec describes at 7.9 EXPOSED with eight unused
# directives. D-072 adds them; this records whether that moved the number.
if command -v systemd-analyze >/dev/null 2>&1; then
  score=$(systemd-analyze security symbiotd.service 2>/dev/null | tail -1)
  say "systemd-analyze security: $score"
  mark note "unit hardening score recorded" "$score (S10 measured 7.9 EXPOSED before D-072)"
else
  mark note "systemd-analyze not present" "cannot score the unit in this image"
fi

# ------------------------------------------- 7.5 the bwrap AppArmor profile
#
# This is the whole reason the acceptance VM is Ubuntu 24.04 rather than
# something older: 24.04 sets kernel.apparmor_restrict_unprivileged_userns=1
# by default and bwrap ships no profile, so this is the only image where the
# profile is load-bearing rather than decorative.
if [ -f /etc/apparmor.d/symbiot-bwrap ]; then
  mark ok "the package installed the bwrap AppArmor profile" "/etc/apparmor.d/symbiot-bwrap"
  if command -v aa-status >/dev/null 2>&1 && aa-status 2>/dev/null | grep -q "bwrap"; then
    mark ok "the profile is loaded into the kernel" "$(aa-status 2>/dev/null | grep -m1 bwrap | tr -d ' ')"
  else
    mark note "the profile is installed but not reported loaded" \
      "postinst load is best-effort; aa-status: $(command -v aa-status >/dev/null && echo present || echo absent)"
  fi
  # The profile must grant a namespace and NO file rule. A profile that hands
  # bwrap file access makes the sandbox's own rules stop being what decides
  # what a command can see.
  if grep -q "userns," /etc/apparmor.d/symbiot-bwrap && \
     ! grep -Ev "^[[:space:]]*(#|$)" /etc/apparmor.d/symbiot-bwrap | grep -qE " (r|w|rw),"; then
    mark ok "the profile grants a namespace and no file rule" "userns, only"
  else
    mark no "the profile grants a namespace and no file rule" "it has a file rule"
  fi
  # And the thing it exists for: can an unprivileged user actually make one?
  #
  # bwrap is installed HERE, as a test prerequisite, not as a dependency. The
  # Agent's package deliberately does not depend on it — a headless Agent
  # needs no sandbox, and the App's package is the one that declares
  # `Depends: bubblewrap`. But a profile for a binary that is absent proves
  # nothing, and this is the only check that exercises what the profile is
  # for, so the test supplies the binary itself.
  if ! command -v bwrap >/dev/null 2>&1; then
    apt-get install -y -qq bubblewrap >/tmp/bwrap-install.log 2>&1 \
      && say "installed bubblewrap as a test prerequisite" \
      || say "could not install bubblewrap: $(tail -1 /tmp/bwrap-install.log)"
  fi
  if command -v bwrap >/dev/null 2>&1; then
    # /lib64 matters: it holds the ELF interpreter, and without it exec
    # reports "No such file or directory" for the BINARY, which reads as a
    # blocked sandbox and is not one. That is the bug this check found in
    # `sandbox::usable()` on 2026-10-21; keep the list complete.
    probe=/usr/bin/true
    [ -f "$probe" ] || probe=/bin/true
    if setpriv --reuid 1000 --regid 1000 --clear-groups \
         bwrap --unshare-user --ro-bind /usr /usr --ro-bind /bin /bin \
               --ro-bind /lib /lib --ro-bind /lib64 /lib64 \
               --ro-bind /etc /etc "$probe" 2>/tmp/bwrap.err; then
      mark ok "an unprivileged user can create a sandbox" "bwrap --unshare-user succeeded"
    else
      mark no "an unprivileged user can create a sandbox" \
        "$(tr -d '\n' </tmp/bwrap.err | cut -c1-160)"
    fi
  else
    mark no "bwrap is available to test the profile with" \
      "could not install bubblewrap, so the profile is untested against a real sandbox"
  fi
else
  mark no "the package installed the bwrap AppArmor profile" "/etc/apparmor.d/symbiot-bwrap is absent"
fi

# --------------------------------------------------------- 8. purge is clean
systemctl stop symbiotd 2>/dev/null
if apt-get purge -y -qq symbiot >/tmp/purge.log 2>&1; then
  mark ok "purge completes without prompts" "exit 0"
else
  mark no "purge completes" "$(tail -3 /tmp/purge.log | tr '\n' ' ' | cut -c1-200)"
fi
left=""
for p in /etc/symbiot /var/lib/symbiot /run/symbiot /usr/bin/symbiotd /usr/bin/symbiot \
         /lib/systemd/system/symbiotd.service /usr/share/symbiot \
         /etc/apparmor.d/symbiot-bwrap; do
  [ -e "$p" ] && left="$left $p"
done
getent group symbiot >/dev/null && left="$left group:symbiot"
if [ -z "$left" ]; then
  mark ok "purge leaves nothing behind" "config, store, binaries, unit and group all gone"
else
  mark no "purge leaves nothing behind" "still present:$left"
fi

echo "ACCEPT_SUMMARY {\"kernel\":\"$(uname -r)\",\"pass\":$PASS,\"fail\":$FAIL,\"noted\":$NOTED}"
echo "ACCEPT_DONE"
