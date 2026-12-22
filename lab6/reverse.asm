|[000d00] com.example.crackme.mainactivity.checklicense:()v
|0000: move-object v0, v7
|0001: move-object v4, v0
|0002: iget-object v4, v4, lcom/example/crackme/mainactivity;.inputfield:landroid/widget/edittext; // field@0002
|0004: invoke-virtual {v4}, landroid/widget/edittext;.gettext:()landroid/text/editable; // method@0009
|0007: move-result-object v4
|0008: invoke-interface {v4}, landroid/text/editable;.tostring:()ljava/lang/string; // method@0003
|000b: move-result-object v4
|000c: move-object v2, v4
|000d: move-object v4, v2
|000e: invoke-virtual {v4}, ljava/lang/string;.length:()i // method@0029 # v4.length()
|0011: move-result v4 // store length of password into v4
|0012: const/16 v5, #int 8 // #8 // v5 = 8;
|0014: if-ne v4, v5, 0034 // +0020 # check that v4 == v5, otherwise access is not granted
|0016: move-object v4, v2 # i guess it loads string into v2?
|0017: const-string v5, "77" // string@0006 # v5 = "77";
       # check that v4 starts with 77
|0019: invoke-virtual {v4, v5}, ljava/lang/string;.startswith:(ljava/lang/string;)z // method@002a
|001c: move-result v4
|001d: if-eqz v4, 0034 // +0017 # if it doesn't then we failed
|001f: move-object v4, v2
|0020: const-string v5, "1" // string@0004 # v5 = "1";
       # let's check that it ends with 1
|0022: invoke-virtual {v4, v5}, ljava/lang/string;.endswith:(ljava/lang/string;)z // method@0028
|0025: move-result v4
|0026: if-eqz v4, 0034 // +000e
|0028: move-object v4, v0
       # access condition: 
       # 1) length of 8
       # 2) begins with 77
       # 3) ends with 1
|0029: const-string v5, "access granted" // string@0008
|002b: const/4 v6, #int 1 // #1
|002c: invoke-static {v4, v5, v6}, landroid/widget/toast;.maketext:(landroid/content/context;ljava/lang/charsequence;i)landroid/widget/toast; // method@000e
|002f: move-result-object v4
|0030: invoke-virtual {v4}, landroid/widget/toast;.show:()v // method@000f
|0033: return-void
|0034: move-object v4, v0
|0035: const-string v5, "invalid key" // string@000f
|0037: const/4 v6, #int 0 // #0
|0038: invoke-static {v4, v5, v6}, landroid/widget/toast;.maketext:(landroid/content/context;ljava/lang/charsequence;i)landroid/widget/toast; // method@000e
|003b: move-result-object v4
|003c: invoke-virtual {v4}, landroid/widget/toast;.show:()v // method@000f
|003f: goto 0033 // -000c

