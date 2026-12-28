Name:           tomos-winmode
Version:        0.1.0
Release:        1%{?dist}
Summary:        TomOS Windows Mode manager and KDE Plasma 6 widget
License:        GPL-3.0-or-later
URL:            https://github.com/Spruhantom/Tomos-windowsmode
Source0:        https://github.com/Spruhantom/Tomos-windowsmode/archive/refs/tags/v%{version}.tar.gz
BuildRequires:  rust cargo
Requires:       libvirt-daemon-kvm
Requires:       libvirt-client
Requires:       qemu-kvm
Requires:       freerdp
Requires:       plasma-workspace
Requires:       qt6-qtdeclarative

%description
Rust-based manager for a Windows virtual machine integrated with KDE Plasma 6.

%prep
%autosetup -n TomOS-windowsmode-%{version}

%build
cargo build --release --locked

%install
install -Dpm0755 target/release/tomos-winmode %{buildroot}%{_bindir}/tomos-winmode
install -Dpm0644 packaging/plasma/org.tomos.winmode/metadata.json %{buildroot}%{_datadir}/plasma/plasmoids/org.tomos.winmode/metadata.json
install -Dpm0644 packaging/plasma/org.tomos.winmode/contents/ui/main.qml %{buildroot}%{_datadir}/plasma/plasmoids/org.tomos.winmode/contents/ui/main.qml
install -Dpm0644 LICENSE %{buildroot}%{_licensedir}/%{name}/LICENSE

%files
%{_bindir}/tomos-winmode
%{_datadir}/plasma/plasmoids/org.tomos.winmode/
%{_licensedir}/%{name}/LICENSE
