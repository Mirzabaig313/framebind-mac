"""The Mac's own counters, and a way to start an app so that all its processes can be found.

Nothing here knows an app. Python 3 of the Mac's developer tools is enough.
"""

import ctypes
import errno
import os
import signal

lib = ctypes.CDLL("/usr/lib/libSystem.B.dylib", use_errno=True)

RUSAGE_INFO_V4 = 4
PROC_PIDT_SHORTBSDINFO = 13
HOST_CPU_LOAD_INFO = 3
SPAWN_SETPGROUP, SPAWN_SETSIGDEF, SPAWN_CLOEXEC_DEFAULT = 0x2, 0x4, 0x4000


def fields(names, kind):
    return [(name, kind) for name in names.split()]


class RusageInfo(ctypes.Structure):
    """rusage_info_v4 of <sys/resource.h>."""

    _fields_ = [("uuid", ctypes.c_uint8 * 16)] + fields(
        "user_time system_time pkg_idle_wkups interrupt_wkups pageins wired_size resident_size "
        "phys_footprint start_abstime exit_abstime child_user_time child_system_time "
        "child_pkg_idle_wkups child_interrupt_wkups child_pageins child_elapsed_abstime "
        "diskio_bytesread diskio_byteswritten qos_default qos_maintenance qos_background "
        "qos_utility qos_legacy qos_user_initiated qos_user_interactive billed_system_time "
        "serviced_system_time logical_writes lifetime_max_phys_footprint instructions cycles "
        "billed_energy serviced_energy interval_max_phys_footprint runnable_time",
        ctypes.c_uint64,
    )


class ShortInfo(ctypes.Structure):
    """proc_bsdshortinfo of <sys/proc_info.h>."""

    _fields_ = (
        fields("pid ppid pgid status", ctypes.c_uint32)
        + [("comm", ctypes.c_char * 16)]
        + fields("flags uid gid ruid rgid svuid svgid reserved", ctypes.c_uint32)
    )


class Timebase(ctypes.Structure):
    _fields_ = fields("numer denom", ctypes.c_uint32)


_timebase = Timebase()
lib.mach_timebase_info(ctypes.byref(_timebase))
# proc_pid_rusage counts processor time in ticks of the Mach clock.
SECONDS_PER_TICK = _timebase.numer / _timebase.denom / 1e9


class Usage:
    """What one process has used so far."""

    def __init__(self, info):
        self.start = info.start_abstime
        self.cpu_s = (info.user_time + info.system_time) * SECONDS_PER_TICK
        self.footprint = info.phys_footprint
        self.peak = info.lifetime_max_phys_footprint


def usage(pid):
    """None when the process is gone. Raises when the system refuses to answer."""
    info = RusageInfo()
    if lib.proc_pid_rusage(pid, RUSAGE_INFO_V4, ctypes.byref(info)) == 0:
        return Usage(info)
    code = ctypes.get_errno()
    if code == errno.ESRCH:
        return None
    raise OSError(code, f"no counters of process {pid}: {os.strerror(code)}")


def _all_pids():
    room = lib.proc_listallpids(None, 0) + 64
    pids = (ctypes.c_int * room)()
    count = lib.proc_listallpids(pids, ctypes.sizeof(pids))
    return [pid for pid in pids[:count] if pid > 0]


def processes_of(root):
    """The app's processes: `root`, their children, and the helpers that the system started for
    them. A web view's helpers are children of launchd, but the system notes who answers for them.
    """
    parents = {}
    info = ShortInfo()
    for pid in _all_pids():
        size = ctypes.sizeof(info)
        if lib.proc_pidinfo(pid, PROC_PIDT_SHORTBSDINFO, 0, ctypes.byref(info), size) == size:
            parents[pid] = {info.ppid, lib.responsibility_get_pid_responsible_for_pid(pid)}
    found, grown = {root}, True
    while grown:
        more = {pid for pid, over in parents.items() if pid not in found and over & found}
        found |= more
        grown = bool(more)
    return found


def machine_cpu_s():
    """The processor time that the whole machine has used, over all its cores."""
    ticks, count = (ctypes.c_uint32 * 4)(), ctypes.c_uint32(4)
    if lib.host_statistics(lib.mach_host_self(), HOST_CPU_LOAD_INFO, ticks, ctypes.byref(count)):
        raise OSError("the machine's processor time cannot be read")
    user, system, _idle, nice = ticks
    return (user + system + nice) / os.sysconf("SC_CLK_TCK")


def _checked(code):
    if code != 0:
        raise OSError(code, os.strerror(code))


def start(program, arguments, folder, output, errors):
    """Starts a program with its standard output and error on two open files, and returns its id.

    The new process answers for itself. Otherwise its helpers would count as the terminal's, and
    `processes_of` could not tell whose they are.
    """
    attributes, actions = ctypes.c_void_p(), ctypes.c_void_p()
    _checked(lib.posix_spawnattr_init(ctypes.byref(attributes)))
    _checked(lib.posix_spawn_file_actions_init(ctypes.byref(actions)))
    try:
        # Python ignores SIGPIPE, and a program would inherit that.
        defaults = ctypes.c_uint32(1 << (signal.SIGPIPE - 1))
        _checked(lib.posix_spawnattr_setsigdefault(ctypes.byref(attributes), ctypes.byref(defaults)))
        _checked(lib.posix_spawnattr_setpgroup(ctypes.byref(attributes), 0))
        flags = SPAWN_SETPGROUP | SPAWN_SETSIGDEF | SPAWN_CLOEXEC_DEFAULT
        _checked(lib.posix_spawnattr_setflags(ctypes.byref(attributes), ctypes.c_short(flags)))
        _checked(lib.responsibility_spawnattrs_setdisclaim(ctypes.byref(attributes), 1))
        to = ctypes.byref(actions)
        _checked(lib.posix_spawn_file_actions_addopen(to, 0, b"/dev/null", os.O_RDONLY, 0))
        _checked(lib.posix_spawn_file_actions_adddup2(to, output, 1))
        _checked(lib.posix_spawn_file_actions_adddup2(to, errors, 2))
        _checked(lib.posix_spawn_file_actions_addchdir_np(to, os.fsencode(folder)))
        words = [os.fsencode(word) for word in [program, *arguments]]
        variables = [os.fsencode(f"{name}={value}") for name, value in os.environ.items()]
        pid = ctypes.c_int()
        _checked(
            lib.posix_spawn(
                ctypes.byref(pid),
                words[0],
                to,
                ctypes.byref(attributes),
                (ctypes.c_char_p * (len(words) + 1))(*words, None),
                (ctypes.c_char_p * (len(variables) + 1))(*variables, None),
            )
        )
        return pid.value
    finally:
        lib.posix_spawnattr_destroy(ctypes.byref(attributes))
        lib.posix_spawn_file_actions_destroy(ctypes.byref(actions))
