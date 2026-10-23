# Symbiot GPT Agent

This branch contains the standalone `symbiotd` Agent, its eBPF probe crates, Debian package builder, Agent tests, and the [install and connection guide](docs/standalone-agent.md). It does not contain the desktop App.

To get only this branch:

~~~sh
git clone --single-branch --branch gpt/standalone-agent https://github.com/ekshm4/symbiot.git symbiot-gpt-agent
~~~

Build the Agent package here, install it on each monitored Linux PC, and connect from the main Symbiot GPT desktop over direct OpenSSH. Each Agent keeps its own identity and encrypted store. The desktop never needs an Agent TCP port.

The Agent sources here are a **copy** of the `gpt/frontend-replacement` branch. Changes to that branch are not automatically included here; sync and retest this branch before building a newer package. The original `symbiot` checkout and the Agent inside `symbiot-gpt` stay in place.
