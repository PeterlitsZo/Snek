function newfilename() {
    perl -e '$f=shift; $f =~ s{\.([a-z]+)\.[^.]+$}{.\1}; print $f' \
        -- $1
}

for LANG in zh_CN zh_TW ja_JP ko_KR es_ES fr_FR de_DE pt_BR en_US; do
    mkdir -p docs/$LANG/
    for FILENAME in $(ls docs); do
        if [[ $FILENAME == *".lingua" ]]; then
            lingua \
                -v lang=:$LANG \
                -o docs/$LANG/$(newfilename $FILENAME) \
                docs/$FILENAME
        fi
    done
done

lingua README.md.lingua
