Name:           tomos-winmode
Version:        0.1.0
Release:        1%{?dist}
Summary:        TomOS Windows Mode VM manager for Linux
License:        GPL-3.0-or-later
URL:            https://github.com/Spruhantom/Tomos-windowsmode
Source0:        https://github.com/Spruhantom/Tomos-windowsmode/archive/refs/tags/v%{version}.tar.gz
BuildRequires:  rust cargo
BuildRequires:  libvirt-devel
BuildRequires:  pkgconf-pkg-config
Requires:       libvirt-client

%description
Rust-based manager for a Windows virtual machine on Linux using libvirt.

%prep
%autosetup -n Tomos-windowsmode-%{version}

%build
cargo build --release --locked

%install
install -Dpm0755 target/release/tomos-winmode %{buildroot}%{_bindir}/tomos-winmode
install -Dpm0644 LICENSE %{buildroot}%{_licensedir}/%{name}/LICENSE

%files
%{_bindir}/tomos-winmode
%{_licensedir}/%{name}/LICENSE
