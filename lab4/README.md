# Лабораторная 4

1. Каковы размеры обычной и упакованной структур? Совпадает ли размер упакованной структуры с суммой размеров её полей?

```
Mixed size: 32
PackedMixed size: 16
```

2. Если вы получили предупреждение или сообщение об ошибке при попытке взять адрес, приведите его дословно. Почему чтение невыровненного поля через указатель может быть проблемой?

```
error[E0793]: reference to field of packed struct is unaligned
  --> src/main.rs:37:21
   |
37 |     let reference = &packed_mixed.d;
   |                     ^^^^^^^^^^^^^^^
   |
   = note: this struct is 1-byte aligned, but the type of this field may require higher alignment
   = note: creating a misaligned reference is undefined behavior (even if that reference is never dereferenced)
   = help: copy the field contents to a local variable, or replace the reference with a raw pointer and use `read_unaligned`/`write_unaligned` (loads and stores via `*p` must be properly aligned even when using raw pointers)
```

Ну *rust* это лучший язык, поэтому он сразу меня остановил, поскольку не на всех архитектурах это будет работать. 

3. Какое время выполнения показал каждый вариант? Какое получилось ускорение SoA относительно AoS?

```
admin@debian:~/lab/lab4/task2$ cargo run --release
   Compiling task2 v0.1.0 (/mnt/shared/lab/lab4/task2)
    Finished `release` profile [optimized] target(s) in 0.21s
     Running `target/release/task2`
Benchmarking AOS
AOS Time 16 ms
SOA Time 6 ms
admin@debian:~/lab/lab4/task2$ cargo run --release
    Finished `release` profile [optimized] target(s) in 0.03s
     Running `target/release/task2`
Benchmarking AOS
AOS Time 6 ms
SOA Time 3 ms
admin@debian:~/lab/lab4/task2$ cargo run --release
    Finished `release` profile [optimized] target(s) in 0.03s
     Running `target/release/task2`
Benchmarking AOS
AOS Time 7 ms
SOA Time 3 ms
```

4. Сколько полезных байтов приходится на одну кэш-линию при обработке данных в каждом варианте? 
Размер структуры 28 байт, при AoS на кеш линии (в моем случаи 128 байт) будет 4 частицы (в целом возможен и случай 5, но не полных частиц, если расположить данные как x, vx, y, vy, z, vz, ...). В случае в SoA вся кеш линия забита полностью под одну операцию: сложение.

5. Почему при обработке массива SoA компилятору проще использовать SIMD-инструкции, чем при обработке AoS?
На моём M3 инструкция для загрузки в регистры NEON выглядит так: `ldr q0, [x2], #16`, то есть грузится последовательные байты по определённому адресу,
при использовании SoA эти байты исходно лежат рядом физически, что упрощает векторизацию.

6. Для какого типа нагрузки вариант AoS может оказаться предпочтительнее SoA? Приведите пример доступа к данным, при котором это возможно.
SoA хорошо работает при последовательном доступ к данным, если доступ к данным хаотичный, то выигрываем AoS (в этом случае данные для выражения будут далеко друг от друга).

# Дополнительная задача

7. Какое время выполнения показал каждый вариант? Во сколько раз вариант B быстрее или медленнее варианта A?

```bash
admin@debian:~/lab/lab4/additional$ taskset -c 0,1 ./target/release/additional
Time: 1438.55 ms
admin@debian:~/lab/lab4/additional$ taskset -c 0,1 ./target/release/additional padded
Time: 387.34 ms
```

Ускорение: 3.7x 

8. Подтвердили ли вы, что потоки выполнялись на разных ядрах? Как именно?

```bash
taskset -c 0,1 ./target/release/additional & pid=$!;
while kill -0 "$pid" 2>/dev/null; do
  ps -T -p "$pid" -o tid,psr,pcpu,comm;
  sleep 0.1;
done
```

```bash
TID PSR %CPU COMMAND
    867   1  0.0 additional
    869   1 90.9 additional
    870   0 90.9 additional
```

9. Почему вариант A может работать медленно, если потоки изменяют разные счётчики и не обращаются к данным друг друга?

Пpотoкοл кοгepeнтнoсти кэшa (например, MESI). Кoгдa Ядро 0 измeняeт c1, оно перевoдит вcю 64-байтную кэш-линию в cοcтояниe Моdifіеd, инвaлидируя её кοпию в L1-кэшe Ядpa 1. Кοгдa Ядpо 1 xοчeт изменить c2 (кοторый нaxoдитcя в той жe линии), проиcxодит прοмах кэшa.‍ Ядрο 1 вынуждено ждaть, пока Ядpо 0 сбрοсит οбнοвлённую линию в пaмять/L3, поcлe чегο Ядpо 1 зaгружaeт её ceбe. Возникает "пинг-понг" кэш-линиями пο cиcтeмной шине

10. Как, по вашему прогнозу, изменение числа потоков повлияет на проблему в варианте A? Почему?

Добавление потоков, работающиx с той жe кэш-линией,‌ усугубит проблему. Кoнкуpeнция зa шину и контроллep памяти стaнeт узким местoм, и время выполнeния будет деградиpoвaть линeйнo или дажe суперлинeйно из-за pоcта накладныx pacxοдoв на поддержание кoгерентнocти.

11. В какой кэш-линии отчёт показывает наибольшую конкуренцию?

В виртуальной машине работающей на m3 процессоре происходит такая ошибка:

```
perf c2c record -- ./target/release/additional
failed: no PMU supports the memory events
```

Performance Monitoring Unit (PMU) это компонент в процессоре считающий количество опередленных событий, например cache hit, однако гипервизор не предоставляет доступ к возможностям PMU M3, поэтому видна эта ошибка. Но если бы всё было хорошо, то нас бы интересовало бы поле HITM, у самой активной кеш линии это число было бы больше.

12. Как результаты `perf c2c` подтверждают или опровергают выводы, сделанные по времени выполнения на этапе 1?

Оно не работает, однако, если бы всё было хорошо, то при false sharing мы увидeли бы высокие HITM на обоих счетчиках, так как они лежат на общей кеш линии.

