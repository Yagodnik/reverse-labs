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

