project('gtk4', 'rust',
	version: '4.6.2',
  meson_version: '>= 0.59',
  license: ''
)

dependency('glib-2.0', version: '>= 2.56')
dependency('gio-2.0', version: '>= 2.56')
dependency('gtk4', version: '>= 4.10')
dependency('libadwaita-1', version: '>=1.7.6')
#dependency('gstreamer-1.0', version: '>= 1.18')
#dependency('gstreamer-base-1.0', version: '>= 1.18')
#dependency('gstreamer-plugins-base-1.0', version: '>= 1.18')

cargo = find_program('cargo')
glib_compile_schemas = find_program('glib-compile-schemas')

version = meson.project_version()

prefix = get_option('prefix')
bindir = prefix / get_option('bindir')
localedir = prefix / get_option('localedir')

datadir = prefix / get_option('datadir')
pkgdatadir = datadir / meson.project_name()
iconsdir = datadir / 'icons'
podir = meson.project_source_root () / 'po'
gettext_package = meson.project_name()
 application_id = 'com.example.gtk4'
object_path = '/com/example/gtk4/SearchProvider'
 profile = 'default'
 version_suffix = ''
gnome = import('gnome')

subdir('data')
subdir('src')

