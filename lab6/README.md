# Лабораторная 6

## Android

Надо найти пароль от файлика, как известно apk это просто zip архив, если разархивировать его, то помимо служебных файлов увидим .dex код.

Это код виртуальной машины dalvik, используем утилиту dexdump.

```
dexdump -d classes.dex > output.txt
```

В самом приложении нет ничего кроме кнопки и поля, поэтому поиска по слову `click` легко найти метод, отвечающий за обработку нажатия:

```
  Virtual methods   -
    #0              : (in Lcom/example/crackme/MainActivity$100000000;)
      name          : 'onClick'
      type          : '(Landroid/view/View;)V'
      access        : 0x0001 (PUBLIC)
      code          -
      registers     : 6
      ins           : 2
      outs          : 1
      insns size    : 9 16-bit code units
000c88:                                        |[000c88] com.example.crackme.MainActivity$100000000.onClick:(Landroid/view/View;)V
000c98: 0740                                   |0000: move-object v0, v4
000c9a: 0751                                   |0001: move-object v1, v5
000c9c: 0703                                   |0002: move-object v3, v0
000c9e: 5433 0100                              |0003: iget-object v3, v3, Lcom/example/crackme/MainActivity$100000000;.this$0:Lcom/example/crackme/MainActivity; // field@0001
000ca2: 7110 1500 0300                         |0005: invoke-static {v3}, Lcom/example/crackme/MainActivity;.access$1000002:(Lcom/example/crackme/MainActivity;)V // method@0015
000ca8: 0e00                                   |0008: return-void
```

конкретно нас тут интересует вызов метода `access`, вот его код:

```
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
```

Этот код примерно эквивалентен этому:

```java
void checkLicense() {
    String key = inputField.getText().toString();

    if (key.length() == 8
            && key.startsWith("77")
            && key.endsWith("1")) {
        Toast.makeText(this, "access granted",
                       Toast.LENGTH_LONG).show();
    } else {
        Toast.makeText(this, "invalid key",
                       Toast.LENGTH_SHORT).show();
    }
}
```

Вбиваем любую последовательность длины 8, начинающуюся с 77 и заканчивающуюся на 1, например 77000001.

![cracked](cracked.png)

## Elf

Используя команду `objdump -d -M intel sus > output.txt`, получим исходник, нас интересует функция main

```asm
0000000000400476 <main>:
  400476:	55                   	push   rbp
  400477:	48 89 e5             	mov    rbp,rsp
  40047a:	48 83 ec 10          	sub    rsp,0x10
  40047e:	bf d8 11 40 00       	mov    edi,0x4011d8
  400483:	e8 e8 fe ff ff       	call   400370 <puts@plt>
  400488:	bf f4 11 40 00       	mov    edi,0x4011f4
  40048d:	e8 de fe ff ff       	call   400370 <puts@plt>
  400492:	bf 10 12 40 00       	mov    edi,0x401210
  400497:	e8 d4 fe ff ff       	call   400370 <puts@plt>
  40049c:	48 8d 45 fc          	lea    rax,[rbp-0x4]
  4004a0:	48 89 c6             	mov    rsi,rax
  4004a3:	bf 35 12 40 00       	mov    edi,0x401235
  4004a8:	b8 00 00 00 00       	mov    eax,0x0
  4004ad:	e8 ce fe ff ff       	call   400380 <__isoc23_scanf@plt>
  4004b2:	8b 45 fc             	mov    eax,DWORD PTR [rbp-0x4]
  4004b5:	3d c9 b3 ab 72       	cmp    eax,0x72abb3c9
  4004ba:	75 0c                	jne    4004c8 <main+0x52>
  4004bc:	bf 40 12 40 00       	mov    edi,0x401240
  4004c1:	e8 aa fe ff ff       	call   400370 <puts@plt>
  4004c6:	eb 0a                	jmp    4004d2 <main+0x5c>
  4004c8:	bf 64 12 40 00       	mov    edi,0x401264
  4004cd:	e8 9e fe ff ff       	call   400370 <puts@plt>
  4004d2:	b8 00 00 00 00       	mov    eax,0x0
  4004d7:	c9                   	leave
  4004d8:	c3                   	ret
```

Конкретно эти 4 строчки нас очень привлекают, там сравнивается ввод:

```asm
  4004ad:	e8 ce fe ff ff       	call   400380 <__isoc23_scanf@plt>
  4004b2:	8b 45 fc             	mov    eax,DWORD PTR [rbp-0x4]
  4004b5:	3d c9 b3 ab 72       	cmp    eax,0x72abb3c9
  4004ba:	75 0c                	jne    4004c8 <main+0x52>
```

0x72abb3c9 = 1923851209, вбиваем его, повторяем ещё раз, потому что маска 

```
$ readelf -p .rodata sus

String dump of section '.rodata':
  [    10]  Welcome to your first test!
  [    2c]  Please input the password:
  [    48]  WARNING: Please input password twice
  [    6d]  %d\n     <-- наша маска для scanf
  [    78]  Well done, you are a master hacker!
  [    9c]  Wrong password, try again!
```

Ну и программа взломана:

![cracked2](cracked2.png)
