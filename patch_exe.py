import re
def read(p): return open(p,'rb').read()
def page(root,tidy=False):
    s,a,u=(read(f'{root}/assets/{n}') for n in ('screen.html','adapter.js','setup.js'))
    if tidy:  # only indentation and whole-line comments, to make room
        a,u=(re.sub(rb'(?m)^[ \t]*//[^\n]*\n',b'',x) for x in (a,u))
    return s+b"\n<!-- messages-ui -->\n<script>\n"+u+b"</script>\n<script>\n"+a+b"</script>\n"
exe=read('original/MessagesBridge.exe'); old=page('original-source'); new=page('.',True)
print('original page found', exe.count(old), 'old',len(old),'new',len(new))
assert exe.count(old)==1 and len(new)<=len(old)
out=exe.replace(old,new+b' '*(len(old)-len(new))); assert len(out)==len(exe)
open('dist/MessagesBridge.exe','wb').write(out)

