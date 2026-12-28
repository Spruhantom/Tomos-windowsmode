.PHONY: check package

check:
	python3 -m compileall -q upstream/wildos-winmode/winmode
	python3 -m py_compile upstream/wildos-winmode/guest/check-api.py

package:
	cd upstream/wildos-winmode && dpkg-buildpackage -us -uc -b
