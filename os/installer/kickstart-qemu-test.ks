# VEYARA OS Automated Test Kickstart (QEMU CI ONLY)
# WARNING: This kickstart wipes the virtual target disk (/dev/vda) inside an isolated VM.
# NEVER use this kickstart on physical hardware.

text
lang en_US.UTF-8
keyboard us
timezone UTC --utc

zerombr
clearpart --all --initlabel --drives=vda
autopart --type=btrfs --nohome

selinux --enforcing
firewall --enabled --service=mdns
network --bootproto=dhcp --device=link --activate

# Root account stays locked; test user is created without a committed static password.
# Automated CI replaces __TEST_USER_HASH__ in a temporary copy before building test ISOs.
rootpw --lock
user --name=veyara-test --groups=wheel --iscrypted --password=__TEST_USER_HASH__

services --enabled=sshd,veyara-firstboot.service
poweroff
