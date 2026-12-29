# FileTree
- children → is_leaf
  -[x] if children empty
  -[x] if has no dirs
- barrel_file: [see BarrelFile](#BarrelFile)

# BarrelFile
-[x] DoesNotNeed → 
  -[x] is root (known)
  -[x] all children have BarrelFile::DoesNotNeed (known) 
  -[x] is leaf and has no allowed_files  
-[x] Has → index.ts exists → can get it from children
-[x] DoesNotHave → index.ts doesn't exist

