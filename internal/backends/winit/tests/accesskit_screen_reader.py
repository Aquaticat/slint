#!/usr/bin/env python3
"""Runs a Slint window in a hidden KWin and checks its AT-SPI tree and behaviour.

This is the red/green probe for accesskit_winit on winit 0.31. It starts its
own KWin, session bus and private accessibility bus, runs the binary given as
the first argument, and checks that the tree contains a label, a push button
and a slider, that the button can be pressed through AT-SPI, that the changed
text is reported as an AT-SPI property change, and that focus follows.
"""

import argparse
import os
import select
import shutil
import signal
import subprocess
import sys
import tempfile
import time


TIMEOUT_SECONDS = 20


def wait_for(predicate, description, timeout=TIMEOUT_SECONDS):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        result = predicate()
        if result:
            return result
        pump()
        time.sleep(0.05)
    raise TimeoutError(f"timed out waiting for {description}")


def pump():
    if GLib is None:
        return
    context = GLib.MainContext.default()
    while context.pending():
        context.iteration(False)


def start_bus(directory, name):
    os.makedirs(directory, exist_ok=True)
    socket = os.path.join(directory, f"bus-{name}")
    configuration = os.path.join(directory, f"bus-{name}.conf")
    with open(configuration, "w") as file:
        file.write(
            "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\" "
            "\"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">\n"
            "<busconfig><type>session</type><keep_umask/>"
            f"<listen>unix:path={socket}</listen>"
            "<auth>EXTERNAL</auth>"
            "<policy context=\"default\"><allow send_destination=\"*\" eavesdrop=\"true\"/>"
            "<allow eavesdrop=\"true\"/><allow own=\"*\"/></policy>"
            "<limit name=\"max_incoming_bytes\">1000000000</limit>"
            "<limit name=\"max_outgoing_bytes\">1000000000</limit>"
            "</busconfig>\n"
        )
    process = subprocess.Popen(
        ["dbus-daemon", f"--config-file={configuration}", "--nofork", "--print-address=1"],
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        bufsize=1,
    )
    ready, _, _ = select.select([process.stdout], [], [], 5)
    if not ready:
        process.kill()
        stderr = process.stderr.read() if process.stderr else ""
        raise RuntimeError(f"dbus-daemon {name} gave no address: {stderr}")
    address = process.stdout.readline().strip()
    if not address.startswith("unix:"):
        process.kill()
        raise RuntimeError(f"dbus-daemon {name} gave no address: {address!r}")
    return process, address


def find_program(name, extra_directories=()):
    for directory in os.environ.get("PATH", "").split(os.pathsep) + list(extra_directories):
        candidate = os.path.join(directory, name)
        if os.path.isfile(candidate) and os.access(candidate, os.X_OK):
            return candidate
    raise RuntimeError(f"{name} was not found in PATH or {', '.join(extra_directories)}")


def make_session_environment(base):
    home = os.path.join(base, "home")
    runtime = os.path.join(base, "run")
    for directory in (
        home,
        runtime,
        os.path.join(home, ".config"),
        os.path.join(home, ".cache"),
        os.path.join(home, ".local", "share"),
        os.path.join(home, ".local", "state"),
    ):
        os.makedirs(directory, exist_ok=True)
    os.chmod(base, 0o700)
    os.chmod(runtime, 0o700)
    env = {
        "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
        "LANG": "C.UTF-8",
        "NO_COLOR": "1",
        "HOME": home,
        "XDG_CONFIG_HOME": os.path.join(home, ".config"),
        "XDG_CACHE_HOME": os.path.join(home, ".cache"),
        "XDG_DATA_HOME": os.path.join(home, ".local", "share"),
        "XDG_STATE_HOME": os.path.join(home, ".local", "state"),
        "XDG_RUNTIME_DIR": runtime,
        "XDG_CURRENT_DESKTOP": "KDE",
        "XDG_SESSION_TYPE": "wayland",
    }
    with open(os.path.join(env["XDG_CONFIG_HOME"], "kwinrc"), "w") as file:
        file.write("[Windows]\nFocusStealingPreventionLevel=4\n")
    return env


def wait_for_name_owner(connection, name, description):
    deadline = time.monotonic() + TIMEOUT_SECONDS
    while time.monotonic() < deadline:
        result = connection.call_sync(
            "org.freedesktop.DBus",
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "NameHasOwner",
            GLib.Variant("(s)", (name,)),
            GLib.VariantType("(b)"),
            0,
            1000,
            None,
        ).unpack()[0]
        if result:
            return
        time.sleep(0.02)
    raise TimeoutError(f"timed out waiting for {description} ({name})")


def register_accessibility_services(session_address, accessibility_address):
    connection = Gio.DBusConnection.new_for_address_sync(
        session_address,
        Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION,
        None,
        None,
    )
    node_info = Gio.DBusNodeInfo.new_for_xml(
        """
        <node>
          <interface name="org.a11y.Bus">
            <method name="GetAddress">
              <arg type="s" direction="out"/>
            </method>
          </interface>
          <interface name="org.a11y.Status">
            <property name="IsEnabled" type="b" access="readwrite"/>
            <property name="ScreenReaderEnabled" type="b" access="readwrite"/>
          </interface>
        </node>
        """
    )

    def method_call(conn, sender, path, interface, method, parameters, invocation):
        if interface == "org.a11y.Bus" and method == "GetAddress":
            invocation.return_value(GLib.Variant("(s)", (accessibility_address,)))
            return
        invocation.return_error_literal(Gio.DBusError, Gio.DBusError.UNKNOWN_METHOD, method)

    def get_property(conn, sender, path, interface, property_name):
        if interface == "org.a11y.Status" and property_name in ("IsEnabled", "ScreenReaderEnabled"):
            return GLib.Variant("(b)", (True,))
        raise GLib.Error(f"unknown property {property_name}")

    def set_property(conn, sender, path, interface, property_name, value, invocation):
        invocation.return_value(None)
        return True

    for interface_name in ("org.a11y.Bus", "org.a11y.Status"):
        connection.register_object(
            "/org/a11y/bus",
            node_info.lookup_interface(interface_name),
            method_call,
            get_property,
            set_property,
        )
    connection.call_sync(
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "RequestName",
        GLib.Variant("(su)", ("org.a11y.Bus", 0)),
        GLib.VariantType("(u)"),
        0,
        5000,
        None,
    )
    return connection


def node_tree(node, depth=0, limit=64):
    rows = []
    if len(rows) >= limit:
        return rows
    try:
        role = node.get_role_name()
        name = node.get_name()
        states = node.get_state_set()
        focused = states.contains(Atspi.StateType.FOCUSED)
        rows.append((depth, role, name, focused, node.path))
    except Exception as error:
        rows.append((depth, "error", str(error), False, ""))
        return rows
    try:
        for index in range(node.get_child_count()):
            rows.extend(node_tree(node.get_child_at_index(index), depth + 1, limit - len(rows)))
    except Exception as error:
        rows.append((depth + 1, "error", str(error), False, ""))
    return rows


def all_applications():
    desktop = Atspi.get_desktop(0)
    if desktop is None:
        return []
    applications = []
    for index in range(desktop.get_child_count()):
        child = desktop.get_child_at_index(index)
        if child is not None:
            applications.append(child)
    return applications


def describe_tree():
    rows = []
    for application in all_applications():
        rows.extend(node_tree(application))
    return "\n".join(
        f"{'  ' * depth}role={role!r} name={name!r} focused={focused} path={path!r}"
        for depth, role, name, focused, path in rows
    ) or "<empty tree: no application registered>"


def find_node(predicate):
    for application in all_applications():
        stack = [application]
        while stack:
            node = stack.pop()
            try:
                if predicate(node):
                    return node
                for index in range(node.get_child_count()):
                    stack.append(node.get_child_at_index(index))
            except Exception:
                continue
    return None


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary")
    arguments = parser.parse_args()

    runtime_base = os.environ.get("XDG_RUNTIME_DIR") or os.path.join(
        os.path.expanduser("~"), "temp", "agent"
    )
    os.makedirs(runtime_base, exist_ok=True)
    base = tempfile.mkdtemp(prefix="slint-atspi-", dir=runtime_base)
    processes = []
    try:
        env = make_session_environment(base)
        session_bus, session_address = start_bus(os.path.join(base, "run", "bus-only"), "session")
        processes.append(session_bus)
        accessibility_bus, accessibility_address = start_bus(
            os.path.join(base, "run", "bus-only"), "accessibility"
        )
        processes.append(accessibility_bus)

        session_connection = register_accessibility_services(session_address, accessibility_address)

        registryd = find_program(
            "at-spi2-registryd",
            ("/usr/libexec", "/usr/lib", "/usr/local/libexec", "/usr/local/lib"),
        )
        registry_log = open(os.path.join(base, "registryd.log"), "w")
        registry_env = {
            "PATH": env["PATH"],
            "LANG": "C.UTF-8",
            "AT_SPI_BUS_ADDRESS": accessibility_address,
        }
        registry = subprocess.Popen(
            [registryd],
            stdin=subprocess.DEVNULL,
            stdout=registry_log,
            stderr=registry_log,
            env=registry_env,
        )
        processes.append(registry)

        accessibility_connection = Gio.DBusConnection.new_for_address_sync(
            accessibility_address,
            Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT
            | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION,
            None,
            None,
        )
        wait_for_name_owner(
            accessibility_connection,
            "org.a11y.atspi.Registry",
            "at-spi2-registryd on the private accessibility bus",
        )

        fc_cache = subprocess.run(
            ["fc-cache", "-f"],
            env={**env, "DBUS_SESSION_BUS_ADDRESS": session_address, "WAYLAND_DISPLAY": "wayland-hidden-kwin"},
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            timeout=60,
        )
        if fc_cache.returncode != 0:
            raise RuntimeError(f"fc-cache ended with {fc_cache.returncode}")

        kwin_log = open(os.path.join(base, "kwin.log"), "w")
        kwin = subprocess.Popen(
            [
                find_program("kwin_wayland"),
                "--virtual",
                "--no-lockscreen",
                "--no-global-shortcuts",
                "--socket",
                "wayland-hidden-kwin",
                "--width",
                "1280",
                "--height",
                "800",
                "--scale",
                "1",
            ],
            env={**env, "DBUS_SESSION_BUS_ADDRESS": session_address},
            stdin=subprocess.DEVNULL,
            stdout=kwin_log,
            stderr=kwin_log,
        )
        processes.append(kwin)
        socket_path = os.path.join(env["XDG_RUNTIME_DIR"], "wayland-hidden-kwin")
        wait_for(
            lambda: os.path.exists(socket_path),
            "KWin's Wayland socket",
        )
        time.sleep(0.5)

        app_log_path = os.path.join(base, "app.log")
        app_log = open(app_log_path, "w")
        app_env = {
            **env,
            "DBUS_SESSION_BUS_ADDRESS": session_address,
            "WAYLAND_DISPLAY": "wayland-hidden-kwin",
            "AT_SPI_BUS_ADDRESS": accessibility_address,
            "GNOME_ACCESSIBILITY": "1",
            "ACCESSIBILITY_ENABLED": "1",
        }
        app = subprocess.Popen(
            [arguments.binary],
            cwd=env["HOME"],
            env=app_env,
            stdin=subprocess.DEVNULL,
            stdout=app_log,
            stderr=app_log,
        )
        processes.append(app)

        os.environ["DBUS_SESSION_BUS_ADDRESS"] = session_address
        os.environ["AT_SPI_BUS_ADDRESS"] = accessibility_address
        os.environ.pop("NO_AT_BRIDGE", None)
        os.environ.pop("DISPLAY", None)
        os.environ.pop("WAYLAND_SOCKET", None)
        os.environ.pop("XAUTHORITY", None)
        Atspi.init()

        events = []

        def on_event(event):
            try:
                data = event.any_data
                value = data.get_string() if hasattr(data, "get_string") else None
                events.append((event.type, value, str(event.any_data), event.source.path if event.source else None))
            except Exception as error:
                events.append((event.type, None, f"<{error}>", None))

        listener = Atspi.EventListener.new(on_event)
        listener.register("object:property-change:accessible-name")

        try:
            button = wait_for(
                lambda: find_node(
                    lambda node: node.get_role_name() == "push button"
                    and node.get_name() == "Press me"
                ),
                "a push button named 'Press me' in the AT-SPI tree",
            )
        except TimeoutError as error:
            raise AssertionError(f"{error}\n\nwhat the tree held:\n{describe_tree()}") from error

        label = wait_for(
            lambda: find_node(
                lambda node: node.get_role_name() == "label" and node.get_name() == "Before"
            ),
            "a label named 'Before' in the AT-SPI tree",
        )
        slider = wait_for(
            lambda: find_node(
                lambda node: node.get_role_name() == "slider" and node.get_name() == "Level"
            ),
            "a slider named 'Level' in the AT-SPI tree",
        )
        print("tree before the press:")
        print(describe_tree())

        assert button.get_n_actions() >= 1, "the button exposes no AT-SPI action"
        assert button.get_action_name(0) == "click", (
            f"the button's first action is {button.get_action_name(0)!r}, not 'click'"
        )
        assert button.do_action(0), "AT-SPI DoAction on the button was refused"

        wait_for(
            lambda: find_node(
                lambda node: node.get_role_name() == "label" and node.get_name() == "After"
            ),
            "the label named 'After' after the press",
        )
        wait_for(
            lambda: any(
                event_type == "object:property-change:accessible-name"
                and (value == "After" or "After" in description)
                for event_type, value, description, _ in events
            ),
            "an AT-SPI accessible-name change to 'After'",
        )
        print("events seen:")
        for event in events:
            print(f"  {event}")
        print("tree after the press:")
        print(describe_tree())

        assert button.grab_focus(), "AT-SPI GrabFocus on the button was refused"
        wait_for(
            lambda: find_node(
                lambda node: node.get_role_name() == "push button"
                and node.get_name() == "Press me"
                and node.get_state_set().contains(Atspi.StateType.FOCUSED)
            ),
            "the button to carry the AT-SPI focused state",
        )
        print("focus follows: the push button has the AT-SPI focused state")
        listener.deregister()
    finally:
        for process in reversed(processes):
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
        if len(sys.argv) > 1:
            app_log_file = os.path.join(base, "app.log")
            kwin_log_file = os.path.join(base, "kwin.log")
            if os.path.exists(app_log_file):
                text = open(app_log_file).read().strip()
                if text:
                    print("application wrote:\n" + text, file=sys.stderr)
            if os.path.exists(kwin_log_file):
                text = open(kwin_log_file).read().strip()
                if text:
                    print("KWin wrote:\n" + text, file=sys.stderr)
            if os.path.exists(os.path.join(base, "registryd.log")):
                text = open(os.path.join(base, "registryd.log")).read().strip()
                if text:
                    print("at-spi2-registryd wrote:\n" + text, file=sys.stderr)
        shutil.rmtree(base, ignore_errors=True)


if __name__ == "__main__":
    import gi

    gi.require_version("Gio", "2.0")
    gi.require_version("Atspi", "2.0")
    from gi.repository import Gio, GLib, Atspi

    main()
