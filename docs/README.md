# NoName Grammar Usage Guide

## Install ANTLR on Ubuntu

```sh
sudo apt update
sudo apt install -y openjdk-17-jdk wget
cd /usr/local/lib
sudo wget https://www.antlr.org/download/antlr-4.13.1-complete.jar
```

Add to `~/.bashrc`:
```sh
export CLASSPATH=".:/usr/local/lib/antlr-4.13.1-complete.jar:$CLASSPATH"
alias antlr4='java -jar /usr/local/lib/antlr-4.13.1-complete.jar'
alias grun='java org.antlr.v4.gui.TestRig'
```
update
```sh
source ~/.bashrc
```

Build Grammar
```sh
antlr4 NoName.g4
antlr4 -visitor NoName.g4
javac NoName*.java
```

Run test files
```
grun NoName program -tree < example.nn
```


Clean-up
```sh
rm NoName*.java
rm *.class
rm *.tokens
rm *.interp
```
