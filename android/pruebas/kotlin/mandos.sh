#!/bin/bash
# Prueba RexMandos.kt en el computador, sin Android. Baja lo que falte de Maven a ${KC:-/tmp/kc}. Firmado: CAZU
set -e
KC=${KC:-/tmp/kc}; AQUI=$(cd "$(dirname "$0")" && pwd); mkdir -p "$KC"; cd "$KC"
baja() { [ -f "${1##*/}" ] || curl -sfLO "https://repo1.maven.org/maven2/$1"; }
V=2.0.21; K=org/jetbrains/kotlin
for a in kotlin-compiler kotlin-daemon-embeddable kotlin-reflect kotlin-script-runtime kotlin-stdlib; do baja $K/$a/$V/$a-$V.jar; done
baja org/jetbrains/annotations/13.0/annotations-13.0.jar
baja org/jetbrains/kotlinx/kotlinx-coroutines-core-jvm/1.6.4/kotlinx-coroutines-core-jvm-1.6.4.jar
baja org/jetbrains/intellij/deps/trove4j/1.0.20200330/trove4j-1.0.20200330.jar
baja org/json/json/20231013/json-20231013.jar
CP=$(ls annotations-13.0.jar kotlin-*.jar kotlinx-*.jar trove4j-*.jar | tr '\n' ':')
rm -rf mandos; java -cp "$CP" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -cp kotlin-stdlib-$V.jar:json-20231013.jar -d mandos "$AQUI/mandos.kt" "$AQUI/../../rex-movil/kotlin/RexMandos.kt"
java -cp mandos:kotlin-stdlib-$V.jar:json-20231013.jar MandosKt
